// La bulle caméra : la webcam du créateur dans un médaillon rond, en miroir. La fenêtre est
// découpée en disque par le cœur ; cette page remplit ce disque. Elle est visible dans les vidéos.

import { useEffect, useRef } from "react";
import {
  type CameraProblem,
  cameraProblemFrom,
  reportCameraProblem,
  resizeCameraBubble,
  wheelDirection,
} from "@/shared/lib/camera-api";

const WEBCAM_CONSTRAINTS: MediaStreamConstraints = {
  video: true,
  audio: false,
};

/** Prévient le cœur : il ferme la bulle, décoche la case et montre le message (fenêtre protégée). */
function reportProblem(problem: CameraProblem) {
  reportCameraProblem(problem).catch((error: unknown) => {
    console.error("rapport de la caméra impossible", error);
  });
}

/**
 * Allume la webcam par défaut ; elle s'éteint quand la page se ferme ou se recharge. Une webcam
 * absente, occupée, refusée, ou débranchée pendant que la bulle est active (piste `ended`), est
 * rapportée au cœur.
 */
function useWebcam(video: React.RefObject<HTMLVideoElement | null>) {
  useEffect(() => {
    let stream: MediaStream | undefined;
    let isCancelled = false;
    navigator.mediaDevices
      .getUserMedia(WEBCAM_CONSTRAINTS)
      .then((opened) => {
        if (isCancelled || !video.current) {
          // Le montage a déjà été défait (StrictMode) : on relâche tout de suite la webcam.
          for (const track of opened.getTracks()) track.stop();
          return;
        }
        stream = opened;
        video.current.srcObject = opened;
        // Webcam débranchée : la piste se termine ; même message qu'une webcam absente.
        for (const track of opened.getVideoTracks()) {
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
  }, [video]);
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
  useWebcam(video);
  return (
    // `data-tauri-drag-region` : glisser la bulle la déplace (sur le disque comme sur la vidéo,
    // qui reçoit l'attribut aussi : Tauri ne regarde que l'élément cliqué).
    <div
      data-tauri-drag-region
      onWheel={resizeOnWheel}
      className="h-screen w-screen overflow-hidden rounded-full border-[3px] border-(--graphite-900) bg-(--graphite-900)"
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
