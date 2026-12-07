import { useCallback, useEffect, useState } from "react";
import {
  closeFinish,
  type FinishedVideo,
  fetchFinishedVideo,
  listenVideoReady,
  openFinishedVideo,
  openVideosFolder,
  revealFinishedVideo,
} from "@/shared/lib/finish-api";
import { useVideoRename, type VideoRename } from "./use-video-rename";

/** Ce que la fenêtre de fin sait faire de sa vidéo, et ce qu'elle en voit. */
export interface FinishedVideoController extends VideoRename {
  /** `null` tant que le cœur n'a pas répondu. */
  video: FinishedVideo | null;
  /** Le message du cœur après une action refusée (pas de chemin du système, pas d'erreur brute). */
  message: string | null;
  /** Une action (ouvrir, afficher) est en cours : ses boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  open: () => void;
  reveal: () => void;
  openFolder: () => void;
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

// Orchestration : lit la vidéo auprès du cœur et transmet les actions du créateur. Le cœur montre la
// fenêtre une fois sa carte mesurée (`use-finish-window-fit.ts`).
export function useFinishedVideo(): FinishedVideoController {
  const { video, setVideo, refresh } = useVideoFromCore();
  const [message, setMessage] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const renaming = useVideoRename({
    video,
    onRenamed: (renamed) => {
      setVideo(renamed);
      setMessage(null);
    },
    onRefused: refresh,
  });

  // L'action attend le renommage en cours : elle vise la vidéo sous son nom d'alors.
  const run = (action: () => Promise<void>) => {
    setIsBusy(true);
    setMessage(null);
    renaming
      .whenSettled()
      .then(action)
      .catch((error) => {
        // Le cœur écrit un message pour le créateur ; on relit aussi l'état (vidéo devenue introuvable).
        setMessage(typeof error === "string" ? error : null);
        return refresh();
      })
      .finally(() => setIsBusy(false));
  };

  const close = useCallback(() => {
    closeFinish().catch((error) => {
      console.error("fenêtre de fin : fermeture impossible", error);
    });
  }, []);

  return {
    ...renaming,
    video,
    message,
    isBusy,
    open: () => run(openFinishedVideo),
    reveal: () => run(revealFinishedVideo),
    openFolder: () => run(openVideosFolder),
    close,
  };
}
