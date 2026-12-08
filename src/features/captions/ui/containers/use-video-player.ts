import { type RefObject, useCallback, useRef, useState } from "react";
import type { EditorRow } from "./use-editor-rows";

const MS_PER_SECOND = 1000;

/** Ce que l'éditeur sait faire du lecteur : écouter une phrase, savoir si la vidéo ne s'ouvre pas. */
export interface VideoPlayer {
  videoRef: RefObject<HTMLVideoElement | null>;
  /** La vidéo n'a pas pu être ouverte (encore utilisée par un autre programme, déplacée…). */
  hasFailed: boolean;
  /** Règle le lecteur au début de la phrase de ce numéro et lance la lecture. */
  listenTo: (rows: EditorRow[], id: number) => void;
  onError: () => void;
}

// Le lecteur est un `<video>` : le saut et la lecture lui sont demandés, sans copier son état.
// L'échec se note pour une adresse : une vidéo renommée (nouveau chemin) repart sans erreur.
export function useVideoPlayer(videoPath: string | null): VideoPlayer {
  const videoRef = useRef<HTMLVideoElement>(null);
  const [failedPath, setFailedPath] = useState<string | null>(null);

  const listenTo = useCallback((rows: EditorRow[], id: number) => {
    const video = videoRef.current;
    const row = rows.find((candidate) => candidate.id === id);
    if (video === null || row === undefined) return;
    video.currentTime = row.startMs / MS_PER_SECOND;
    // Une lecture refusée (vidéo coupée en route) arrive aussi par l'événement `error` du lecteur.
    video.play().catch((error) => {
      console.error("éditeur des sous-titres : lecture impossible", error);
    });
  }, []);

  return {
    videoRef,
    hasFailed: videoPath !== null && failedPath === videoPath,
    listenTo,
    onError: () => setFailedPath(videoPath),
  };
}
