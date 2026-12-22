import { useCallback, useEffect, useState } from "react";
import {
  closeFinish,
  type FinishedVideo,
  fetchFinishedVideo,
  listenVideoReady,
} from "@/shared/lib/finish-api";
import type { VideoExportController } from "../composites/video-export";
import { type Captions, useCaptions } from "./use-captions";
import { useExport } from "./use-export";
import {
  type SubtitledVersionController,
  useSubtitledVersion,
} from "./use-subtitled-version";
import { useVideoActions } from "./use-video-actions";
import { useVideoRename, type VideoRename } from "./use-video-rename";

/** Ce que la fenêtre de fin sait faire de sa vidéo, et ce qu'elle en voit. */
export interface FinishedVideoController extends VideoRename {
  /** `null` tant que le cœur n'a pas répondu. */
  video: FinishedVideo | null;
  /** Le message du cœur après une action refusée (pas de chemin du système, pas d'erreur brute). */
  message: string | null;
  /** Une action (ouvrir, afficher) est en cours : ses boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  /** Les sous-titres de la vidéo : avancement, résultat, « Annuler ». */
  captions: Captions;
  /** La version sous-titrée : création, résultat, « Ouvrir ». */
  subtitled: SubtitledVersionController;
  /** L'export selon un profil : avancement, résultat, « Annuler ». */
  videoExport: VideoExportController;
  open: () => void;
  reveal: () => void;
  openFolder: () => void;
  /** « Corriger les sous-titres » : ouvre l'éditeur des sous-titres de la vidéo. */
  correctCaptions: () => void;
  close: () => void;
}

// Lit la vidéo auprès du cœur et la relit quand il dit « prête ».
function useVideoFromCore() {
  const [video, setVideo] = useState<FinishedVideo | null>(null);

  const refresh = useCallback(() => {
    return fetchFinishedVideo()
      .then(setVideo)
      .catch((error) => {
        console.error("fenêtre de fin : vidéo introuvable pour le cœur", error);
      });
  }, []);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    // L'écoute se pose avant la première lecture : un « prête » qui arrive pendant le chargement
    // n'est pas manqué (la lecture suivante le montre).
    listenVideoReady(() => void refresh())
      .then((unlisten) => {
        if (isCancelled) unlisten();
        else stopListening = unlisten;
        return refresh();
      })
      .catch((error) => {
        console.error("fenêtre de fin : démarrage impossible", error);
      });
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, [refresh]);

  return { video, setVideo, refresh };
}

function closeFinishWindow() {
  closeFinish().catch((error) => {
    console.error("fenêtre de fin : fermeture impossible", error);
  });
}

// Orchestration : lit la vidéo auprès du cœur et transmet les actions du créateur. Le cœur montre la
// fenêtre une fois sa carte mesurée (`use-finish-window-fit.ts`).
export function useFinishedVideo(): FinishedVideoController {
  const { video, setVideo, refresh } = useVideoFromCore();
  const [message, setMessage] = useState<string | null>(null);
  const renaming = useVideoRename({
    video,
    onRenamed: (renamed) => {
      setVideo(renamed);
      setMessage(null);
    },
    onRefused: refresh,
  });
  const actions = useVideoActions({
    whenSettled: renaming.whenSettled,
    refresh,
    setMessage,
  });

  const captions = useCaptions();
  const subtitled = useSubtitledVersion();
  const videoExport = useExport();

  return {
    ...renaming,
    ...actions,
    video,
    message,
    captions,
    subtitled,
    videoExport,
    close: closeFinishWindow,
  };
}
