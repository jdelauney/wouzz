import { useCallback, useState } from "react";
import {
  createSubtitledVideo,
  openSubtitledVideo,
} from "@/shared/lib/finish-api";
import type { SubtitledVersion } from "../composites/subtitled-version";

export interface SubtitledVersionController {
  version: SubtitledVersion;
  create: () => void;
  open: () => void;
}

// Le message du cœur est déjà écrit pour le créateur ; tout autre échec reste un message générique.
function messageOf(error: unknown): string {
  return typeof error === "string"
    ? error
    : "La version sous-titrée n'a pas pu être créée. La vidéo est intacte.";
}

// Crée la version sous-titrée (une seule fois à la fois) puis l'ouvre. Le cœur garde le chemin du
// fichier : la fenêtre ne le connaît pas.
export function useSubtitledVersion(): SubtitledVersionController {
  const [version, setVersion] = useState<SubtitledVersion>({ kind: "idle" });

  const create = useCallback(() => {
    setVersion({ kind: "creating" });
    createSubtitledVideo()
      .then(() => setVersion({ kind: "created", openError: null }))
      .catch((error) =>
        setVersion({ kind: "failed", message: messageOf(error) }),
      );
  }, []);

  const open = useCallback(() => {
    openSubtitledVideo().catch((error) =>
      setVersion({ kind: "created", openError: messageOf(error) }),
    );
  }, []);

  return { version, create, open };
}
