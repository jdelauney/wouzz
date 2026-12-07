import { useCallback, useEffect, useState } from "react";
import {
  type CaptionStatus,
  cancelCaptions,
  fetchCaptionStatus,
  listenCaptionStatus,
} from "@/shared/lib/finish-api";

/** Les sous-titres de la vidéo de la fenêtre : où ils en sont, et « Annuler ». */
export interface Captions {
  /** `null` : la case « Sous-titres » n'était pas cochée, rien à montrer. */
  status: CaptionStatus | null;
  cancel: () => void;
}

// Lit l'état auprès du cœur puis suit ses annonces. L'écoute se pose avant la lecture : un état annoncé
// pendant le chargement n'est pas manqué, et une annonce plus récente que la lecture l'emporte.
export function useCaptions(): Captions {
  const [status, setStatus] = useState<CaptionStatus | null>(null);

  useEffect(() => {
    let isStopped = false;
    let stopListening: (() => void) | undefined;
    let hasAnnouncement = false;
    listenCaptionStatus((announced) => {
      hasAnnouncement = true;
      setStatus(announced);
    })
      .then((unlisten) => {
        if (isStopped) unlisten();
        else stopListening = unlisten;
        return fetchCaptionStatus();
      })
      .then((read) => {
        if (!isStopped && !hasAnnouncement) setStatus(read);
      })
      .catch((error) => {
        console.error("fenêtre de fin : sous-titres illisibles", error);
      });
    return () => {
      isStopped = true;
      stopListening?.();
    };
  }, []);

  const cancel = useCallback(() => {
    cancelCaptions().catch((error) => {
      console.error("fenêtre de fin : annulation impossible", error);
    });
  }, []);

  return { status, cancel };
}
