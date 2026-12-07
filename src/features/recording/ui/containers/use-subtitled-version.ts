import { useCallback, useRef, useState } from "react";
import {
  cancelSubtitledVideo,
  createSubtitledVideo,
  listenSubtitledProgress,
  openSubtitledVideo,
} from "@/shared/lib/finish-api";
import type { SubtitledVersion } from "../composites/subtitled-version";

export interface SubtitledVersionController {
  version: SubtitledVersion;
  create: () => void;
  cancel: () => void;
  open: () => void;
}

// Le message du cœur est déjà écrit pour le créateur ; tout autre échec reste un message générique.
function messageOf(error: unknown): string {
  return typeof error === "string"
    ? error
    : "La version sous-titrée n'a pas pu être créée. La vidéo est intacte.";
}

// Crée la version sous-titrée (une seule fois à la fois) en suivant son avancement, puis l'ouvre. Le
// cœur garde le chemin du fichier : la fenêtre ne le connaît pas. L'écoute se pose avant le départ :
// un avancement annoncé tout de suite n'est pas manqué.
export function useSubtitledVersion(): SubtitledVersionController {
  const [version, setVersion] = useState<SubtitledVersion>({ kind: "idle" });
  const isCancelling = useRef(false);

  const create = useCallback(() => {
    isCancelling.current = false;
    setVersion({ kind: "creating", percent: 0 });
    // Un avancement qui arrive après la fin n'efface pas le résultat.
    listenSubtitledProgress((percent) =>
      setVersion((now) =>
        now.kind === "creating" ? { kind: "creating", percent } : now,
      ),
    )
      .catch((error) => {
        console.error("fenêtre de fin : avancement illisible", error);
        return () => {};
      })
      .then((stopListening) =>
        createSubtitledVideo()
          .then((isCreated) =>
            // `false` : rien n'est créé (proposition refusée, aucune parole, transcription annulée).
            setVersion(
              isCreated === false
                ? isCancelling.current
                  ? { kind: "cancelled" }
                  : { kind: "idle" }
                : { kind: "created", openError: null },
            ),
          )
          .catch((error) =>
            // Annulée par le créateur : le refus du cœur n'est pas un échec à montrer en rouge.
            setVersion(
              isCancelling.current
                ? { kind: "cancelled" }
                : { kind: "failed", message: messageOf(error) },
            ),
          )
          .finally(stopListening),
      );
  }, []);

  const cancel = useCallback(() => {
    isCancelling.current = true;
    cancelSubtitledVideo().catch((error) => {
      console.error("fenêtre de fin : annulation impossible", error);
    });
  }, []);

  const open = useCallback(() => {
    openSubtitledVideo().catch((error) =>
      setVersion({ kind: "created", openError: messageOf(error) }),
    );
  }, []);

  return { version, create, cancel, open };
}
