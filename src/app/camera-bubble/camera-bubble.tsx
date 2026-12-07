// La bulle caméra : la webcam du créateur dans un médaillon rond, en miroir. La fenêtre est
// découpée en disque par le cœur ; cette page remplit ce disque. Elle est visible dans les vidéos.

import { useEffect, useRef } from "react";

// Une fenêtre qui ne reçoit pas le « oui » de Windows à la caméra n'a rien à montrer : le fond
// sombre reste, sans image (les messages d'erreur viennent avec T36).
const WEBCAM_CONSTRAINTS: MediaStreamConstraints = {
  video: true,
  audio: false,
};

/** Allume la webcam par défaut ; elle s'éteint quand la page se ferme ou se recharge. */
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
      })
      .catch((error: unknown) => {
        console.error("webcam indisponible", error);
      });
    return () => {
      isCancelled = true;
      for (const track of stream?.getTracks() ?? []) track.stop();
    };
  }, [video]);
}

export function CameraBubbleWindow() {
  const video = useRef<HTMLVideoElement>(null);
  useWebcam(video);
  return (
    <div className="h-screen w-screen overflow-hidden rounded-full border-[3px] border-[#14141a] bg-[#14141a]">
      {/* Miroir (scaleX(-1)) : le créateur se voit comme dans une glace, vidéo comprise. */}
      <video
        ref={video}
        autoPlay
        muted
        playsInline
        className="h-full w-full -scale-x-100 object-cover"
      />
    </div>
  );
}
