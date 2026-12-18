// La bulle caméra : la webcam du créateur dans un médaillon, en miroir. La fenêtre est découpée par le
// cœur (disque, carré ou rectangle, avec ou sans ombre, selon les Réglages) ; cette page remplit cette forme. Elle est visible
// dans les vidéos. La forme et la caméra voulues viennent du cœur (les Réglages), jamais de la page :
// la caméra est retrouvée par son nom parmi celles de la WebView ; absente ou impossible à ouvrir, la
// caméra par défaut est prise et le cœur prévient le créateur.

import { useEffect, useRef, useState } from "react";
import {
  type BubbleLook,
  bubbleFrame,
  bubbleVideoRadius,
  type CameraProblem,
  cameraProblemFrom,
  fetchBubbleLook,
  findCameraByName,
  listenBubbleLook,
  reportCameraChoiceMissing,
  reportCameraProblem,
  resizeCameraBubble,
  wheelDirection,
} from "@/shared/lib/camera-api";

const WEBCAM_CONSTRAINTS: MediaStreamConstraints = {
  video: true,
  audio: false,
};

// La bulle d'avant les Réglages : ronde, sans ombre, caméra par défaut. Sert si le cœur ne répond pas.
const DEFAULT_LOOK: BubbleLook = {
  shape: "round",
  shadowMargin: 0,
  borderWidth: 3,
  borderColor: "#111114",
  cornerPercent: 44,
  cameraName: null,
  isFullscreen: false,
};

// Le cadre de la bulle, une fois sa forme reçue : fond graphite ; l'épaisseur et la couleur de la
// bordure viennent des Réglages (`bubbleFrame`).
const FRAME_CLASSES =
  "absolute overflow-hidden border-solid bg-(--graphite-900)";

/** Prévient le cœur : il ferme la bulle, décoche la case et montre le message (fenêtre protégée). */
function reportProblem(problem: CameraProblem) {
  reportCameraProblem(problem).catch((error: unknown) => {
    console.error("rapport de la caméra impossible", error);
  });
}

/** La forme et la caméra voulues : lues à l'ouverture, puis suivies quand les Réglages les changent. */
function useBubbleLook(): BubbleLook | null {
  const [look, setLook] = useState<BubbleLook | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    // L'écoute d'abord, la lecture ensuite : aucun changement ne passe entre les deux.
    listenBubbleLook((next) => {
      if (!isCancelled) setLook(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return fetchBubbleLook().then((first) => {
          if (!isCancelled) setLook((current) => current ?? first);
        });
      })
      .catch((error: unknown) => {
        console.error("forme de la bulle illisible", error);
        if (!isCancelled) setLook((current) => current ?? DEFAULT_LOOK);
      });
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  return look;
}

/** Ouvre une caméra par son identifiant, sans son. */
function openDevice(deviceId: string): Promise<MediaStream> {
  return navigator.mediaDevices.getUserMedia({
    video: { deviceId: { exact: deviceId } },
    audio: false,
  });
}

/**
 * Après l'échec de la caméra par défaut (occupée, absente), tente la caméra choisie par son nom : elle peut
 * être libre. Sans elle, l'erreur d'origine remonte, comme avant.
 */
async function openChosenWebcam(
  name: string,
  defaultError: unknown,
): Promise<MediaStream> {
  // Sans liste des caméras, l'erreur d'origine reste celle qui est signalée.
  const devices = await navigator.mediaDevices
    .enumerateDevices()
    .catch(() => null);
  const wanted = devices && findCameraByName(devices, name);
  if (!wanted) throw defaultError;
  return openDevice(wanted.deviceId);
}

/** La webcam qu'on ouvre : `isFallback` dit que la caméra choisie est introuvable ou ne s'ouvre pas (la caméra par défaut la remplace). */
type OpenedWebcam = { stream: MediaStream; isFallback: boolean };

/**
 * Remplace la caméra par défaut déjà ouverte (`first`) par la caméra choisie. Introuvable, ou qui refuse de
 * s'ouvrir (occupée, contraintes impossibles) : la caméra par défaut est rouverte (`isFallback`). La caméra
 * par défaut est relâchée avant : une caméra virtuelle (NVIDIA Broadcast) a besoin de la webcam réelle.
 */
async function replaceByChosen(
  first: MediaStream,
  name: string,
): Promise<OpenedWebcam> {
  const devices = await navigator.mediaDevices
    .enumerateDevices()
    .catch(() => null);
  const wanted = devices && findCameraByName(devices, name);
  if (!wanted) return { stream: first, isFallback: true };
  const current = first.getVideoTracks()[0]?.getSettings().deviceId;
  if (current === wanted.deviceId) return { stream: first, isFallback: false };
  for (const track of first.getTracks()) track.stop();
  try {
    return { stream: await openDevice(wanted.deviceId), isFallback: false };
  } catch (error: unknown) {
    console.error("caméra choisie impossible à ouvrir", error);
    const stream =
      await navigator.mediaDevices.getUserMedia(WEBCAM_CONSTRAINTS);
    return { stream, isFallback: true };
  }
}

/**
 * Ouvre la caméra voulue. Sans nom : la caméra par défaut. Avec un nom : la caméra par défaut est ouverte
 * d'abord (la WebView ne donne les noms des caméras qu'une fois l'accès accordé), puis la caméra de ce nom
 * la remplace ; introuvable ou impossible à ouvrir, la caméra par défaut reste et `isFallback` le dit. Si la
 * caméra par défaut ne s'ouvre pas, la caméra de ce nom est tentée avant de signaler le problème ; la bulle
 * ne se ferme que si les deux échouent.
 */
export async function openWebcam(name: string | null): Promise<OpenedWebcam> {
  let first: MediaStream;
  try {
    first = await navigator.mediaDevices.getUserMedia(WEBCAM_CONSTRAINTS);
  } catch (error: unknown) {
    if (name === null) throw error;
    const stream = await openChosenWebcam(name, error);
    return { stream, isFallback: false };
  }
  if (name === null) return { stream: first, isFallback: false };
  return replaceByChosen(first, name);
}

/**
 * Allume la caméra voulue ; elle s'éteint quand la page se ferme ou se recharge, et se rouvre quand la
 * caméra choisie change. Une webcam absente, occupée, refusée, ou débranchée pendant que la bulle est
 * active (piste `ended`), est rapportée au cœur.
 */
function useWebcam(
  video: React.RefObject<HTMLVideoElement | null>,
  cameraName: string | null,
  isReady: boolean,
) {
  useEffect(() => {
    if (!isReady) return;
    let stream: MediaStream | undefined;
    let isCancelled = false;
    openWebcam(cameraName)
      .then((opened) => {
        if (isCancelled || !video.current) {
          // Le montage a déjà été défait (StrictMode, changement de caméra) : on relâche tout de suite la webcam.
          for (const track of opened.stream.getTracks()) track.stop();
          return;
        }
        stream = opened.stream;
        video.current.srcObject = opened.stream;
        if (opened.isFallback) {
          reportCameraChoiceMissing().catch((error: unknown) => {
            console.error("rapport de la caméra absente impossible", error);
          });
        }
        // Webcam débranchée : la piste se termine ; même message qu'une webcam absente.
        for (const track of opened.stream.getVideoTracks()) {
          track.addEventListener("ended", () => reportProblem("not-found"));
        }
      })
      .catch((error: unknown) => {
        if (isCancelled) return;
        console.error("webcam indisponible", error);
        reportProblem(cameraProblemFrom(error));
      });
    return () => {
      isCancelled = true;
      for (const track of stream?.getTracks() ?? []) track.stop();
    };
  }, [video, cameraName, isReady]);
}

/** Un cran de molette dit seulement « plus grand » ou « plus petit » : le cœur décide de la taille. */
function resizeOnWheel(event: React.WheelEvent) {
  const direction = wheelDirection(event.deltaY);
  if (!direction) return;
  resizeCameraBubble(direction).catch((error: unknown) => {
    console.error("redimensionnement de la bulle impossible", error);
  });
}

/**
 * L'échelle de l'écran où est la bulle. Elle change quand la fenêtre passe sur un écran d'une autre échelle :
 * la requête `(resolution: …dppx)` cesse alors de correspondre ; on relit l'échelle et on se réabonne.
 */
function useDevicePixelRatio(): number {
  const [ratio, setRatio] = useState(() => window.devicePixelRatio);
  useEffect(() => {
    const query = window.matchMedia(`(resolution: ${ratio}dppx)`);
    const onChange = () => setRatio(window.devicePixelRatio);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, [ratio]);
  return ratio;
}

export function CameraBubbleWindow() {
  const video = useRef<HTMLVideoElement>(null);
  const look = useBubbleLook();
  const pixelRatio = useDevicePixelRatio();
  useWebcam(video, look?.cameraName ?? null, look !== null);
  const frame = look ? bubbleFrame(look, pixelRatio) : undefined;
  const videoRadius =
    look && frame ? bubbleVideoRadius(look, frame) : undefined;
  return (
    // `data-tauri-drag-region` : glisser la bulle la déplace (sur le disque comme sur la vidéo,
    // qui reçoit l'attribut aussi : Tauri ne regarde que l'élément cliqué). La bulle est posée dans la
    // fenêtre, à la marge d'ombre des bords ; l'ombre est son `box-shadow`, visible dans la vidéo.
    // Tant que la forme n'est pas reçue, rien ne se dessine (`hidden`) : pas de flash au premier affichage.
    // En plein écran, la fenêtre ne se glisse pas : le cœur ne la déplace plus et la molette n'y fait rien.
    <div
      data-tauri-drag-region={look?.isFullscreen ? undefined : true}
      onWheel={resizeOnWheel}
      style={frame}
      className={look ? FRAME_CLASSES : "hidden"}
    >
      {/* Miroir (scaleX(-1)) : le créateur se voit comme dans une glace, vidéo comprise. La vidéo porte
          aussi le rayon intérieur du cadre : WebView2 ne découpe pas une vidéo par le `overflow-hidden` du parent. */}
      <video
        data-tauri-drag-region={look?.isFullscreen ? undefined : true}
        ref={video}
        autoPlay
        muted
        playsInline
        style={{ borderRadius: videoRadius }}
        className="h-full w-full -scale-x-100 object-cover"
      />
    </div>
  );
}
