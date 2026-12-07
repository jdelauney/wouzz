// La bulle caméra : la webcam du créateur dans un médaillon, en miroir. La fenêtre est découpée par le
// cœur (disque ou carré arrondi, selon les Réglages) ; cette page remplit cette forme. Elle est visible
// dans les vidéos. La forme et la caméra voulues viennent du cœur (les Réglages), jamais de la page :
// la caméra est retrouvée par son nom parmi celles de la WebView ; absente, la caméra par défaut est
// prise et le cœur prévient le créateur.

import { useEffect, useRef, useState } from "react";
import {
  type BubbleLook,
  type CameraProblem,
  cameraProblemFrom,
  fetchBubbleLook,
  findCameraByName,
  listenBubbleLook,
  reportCameraChoiceMissing,
  reportCameraProblem,
  resizeCameraBubble,
  shapeClasses,
  wheelDirection,
} from "@/shared/lib/camera-api";

const WEBCAM_CONSTRAINTS: MediaStreamConstraints = {
  video: true,
  audio: false,
};

// La bulle d'avant les Réglages : ronde, caméra par défaut. Sert si le cœur ne répond pas.
const DEFAULT_LOOK: BubbleLook = { shape: "round", cameraName: null };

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

/**
 * Ouvre la caméra voulue. Sans nom : la caméra par défaut. Avec un nom : la caméra par défaut est ouverte
 * d'abord (la WebView ne donne les noms des caméras qu'une fois l'accès accordé), puis la caméra de ce nom
 * la remplace ; sans caméra de ce nom, la caméra par défaut reste, et `isChosenMissing` le dit.
 */
async function openWebcam(
  name: string | null,
): Promise<{ stream: MediaStream; isChosenMissing: boolean }> {
  const first = await navigator.mediaDevices.getUserMedia(WEBCAM_CONSTRAINTS);
  if (name === null) return { stream: first, isChosenMissing: false };
  const devices = await navigator.mediaDevices.enumerateDevices();
  const wanted = findCameraByName(devices, name);
  if (!wanted) return { stream: first, isChosenMissing: true };
  const current = first.getVideoTracks()[0]?.getSettings().deviceId;
  if (current === wanted.deviceId) {
    return { stream: first, isChosenMissing: false };
  }
  for (const track of first.getTracks()) track.stop();
  const stream = await navigator.mediaDevices.getUserMedia({
    video: { deviceId: { exact: wanted.deviceId } },
    audio: false,
  });
  return { stream, isChosenMissing: false };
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
        if (opened.isChosenMissing) {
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

export function CameraBubbleWindow() {
  const video = useRef<HTMLVideoElement>(null);
  const look = useBubbleLook();
  useWebcam(video, look?.cameraName ?? null, look !== null);
  return (
    // `data-tauri-drag-region` : glisser la bulle la déplace (sur le disque comme sur la vidéo,
    // qui reçoit l'attribut aussi : Tauri ne regarde que l'élément cliqué).
    <div
      data-tauri-drag-region
      onWheel={resizeOnWheel}
      className={`h-screen w-screen overflow-hidden border-[3px] border-(--graphite-900) bg-(--graphite-900) ${shapeClasses(look?.shape ?? "round")}`}
    >
      {/* Miroir (scaleX(-1)) : le créateur se voit comme dans une glace, vidéo comprise. */}
      <video
        data-tauri-drag-region
        ref={video}
        autoPlay
        muted
        playsInline
        className="h-full w-full -scale-x-100 object-cover"
      />
    </div>
  );
}
