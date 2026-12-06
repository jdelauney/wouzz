import { useCallback, useEffect, useState } from "react";
import {
  closeFinish,
  type FinishedVideo,
  fetchFinishedVideo,
  listenVideoReady,
  openFinishedVideo,
  openVideosFolder,
  renameFinishedVideo,
  revealFinishedVideo,
} from "@/shared/lib/finish-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import type { NameFeedback } from "../composites/rename-field";

/** Ce que la fenêtre de fin sait faire de sa vidéo, et ce qu'elle en voit. */
export interface FinishedVideoController {
  /** `null` tant que le cœur n'a pas répondu. */
  video: FinishedVideo | null;
  /** Le message du cœur après une action refusée (pas de chemin du système, pas d'erreur brute). */
  message: string | null;
  isBusy: boolean;
  /** Le retour du cœur au dernier renommage : le refus et sa raison, ou « renommée ». */
  nameFeedback: NameFeedback | null;
  /** Renomme la vidéo (nom tapé, sans extension) ; `true` si elle porte le nouveau nom. */
  rename: (name: string) => Promise<boolean>;
  open: () => void;
  reveal: () => void;
  openFolder: () => void;
  close: () => void;
}

// Orchestration : lit la vidéo auprès du cœur, la relit quand il dit « prête », prévient le cœur quand
// le contenu est affiché (il montre alors la fenêtre), et transmet les actions du créateur.
export function useFinishedVideo(): FinishedVideoController {
  const [video, setVideo] = useState<FinishedVideo | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const [nameFeedback, setNameFeedback] = useState<NameFeedback | null>(null);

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

  // Le cœur montre la fenêtre une fois le contenu affiché : jamais de fenêtre vide.
  const hasVideo = video !== null;
  useEffect(() => {
    if (!hasVideo) return;
    notifyWindowReady().catch((error) => {
      console.error("fenêtre de fin : le cœur n'a pas été prévenu", error);
    });
  }, [hasVideo]);

  const run = (action: () => Promise<void>) => {
    setIsBusy(true);
    setMessage(null);
    action()
      .catch((error) => {
        // Le cœur écrit un message pour le créateur ; on relit aussi l'état (vidéo devenue introuvable).
        setMessage(typeof error === "string" ? error : null);
        return refresh();
      })
      .finally(() => setIsBusy(false));
  };

  // Un nom inchangé ne fait rien. Un refus laisse la vidéo comme elle est (le cœur le garantit) et
  // ne montre que sa raison ; on relit aussi l'état, la vidéo a pu devenir introuvable.
  const rename = async (name: string): Promise<boolean> => {
    if (video === null || name.trim() === video.name) return false;
    setIsBusy(true);
    try {
      const renamed = await renameFinishedVideo(name);
      setVideo(renamed);
      setMessage(null);
      setNameFeedback({ kind: "renamed", fileName: renamed.fileName });
      return true;
    } catch (error) {
      const text =
        typeof error === "string"
          ? error
          : "La vidéo n'a pas pu être renommée.";
      setNameFeedback({ kind: "error", text });
      await refresh();
      return false;
    } finally {
      setIsBusy(false);
    }
  };

  const close = () => {
    closeFinish().catch((error) => {
      console.error("fenêtre de fin : fermeture impossible", error);
    });
  };

  return {
    video,
    message,
    isBusy,
    nameFeedback,
    rename,
    open: () => run(openFinishedVideo),
    reveal: () => run(revealFinishedVideo),
    openFolder: () => run(openVideosFolder),
    close,
  };
}
