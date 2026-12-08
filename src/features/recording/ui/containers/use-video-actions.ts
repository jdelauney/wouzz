import { useState } from "react";
import { openCaptionsEditor } from "@/shared/lib/captions-api";
import {
  openFinishedVideo,
  openVideosFolder,
  revealFinishedVideo,
} from "@/shared/lib/finish-api";

interface VideoActionsOptions {
  /** Se termine quand le renommage en cours est fini : l'action vise la vidéo sous son nom d'alors. */
  whenSettled: () => Promise<void>;
  /** Relit l'état du cœur après un refus (vidéo devenue introuvable). */
  refresh: () => Promise<void>;
  /** Le message du cœur après une action refusée, ou `null` pour l'effacer. */
  setMessage: (message: string | null) => void;
}

// Les actions du créateur sur sa vidéo (ouvrir, afficher, ouvrir le dossier) : une seule à la fois.
export function useVideoActions({
  whenSettled,
  refresh,
  setMessage,
}: VideoActionsOptions) {
  const [isBusy, setIsBusy] = useState(false);

  const run = (action: () => Promise<void>) => {
    setIsBusy(true);
    setMessage(null);
    whenSettled()
      .then(action)
      .catch((error) => {
        // Le cœur écrit un message pour le créateur ; on relit aussi l'état (vidéo devenue introuvable).
        setMessage(typeof error === "string" ? error : null);
        return refresh();
      })
      .finally(() => setIsBusy(false));
  };

  return {
    isBusy,
    open: () => run(openFinishedVideo),
    reveal: () => run(revealFinishedVideo),
    openFolder: () => run(openVideosFolder),
    correctCaptions: () => run(openCaptionsEditor),
  };
}
