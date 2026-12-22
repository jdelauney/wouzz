import { useCallback, useState } from "react";
import {
  cancelExport,
  exportFinishedVideo,
  listenExportProgress,
  openExportedVideo,
} from "@/shared/lib/export-api";
import type {
  VideoExport,
  VideoExportController,
} from "../composites/video-export";

// Le message du cœur est déjà écrit pour le créateur ; tout autre échec reste un message générique.
function messageOf(error: unknown): string {
  return typeof error === "string"
    ? error
    : "L'export n'a pas abouti. La vidéo est intacte.";
}

// Exporte la vidéo en suivant l'avancement, puis l'ouvre. L'écoute se pose avant le départ : un
// avancement annoncé tout de suite n'est pas manqué.
export function useExport(): VideoExportController {
  const [state, setState] = useState<VideoExport>({ kind: "idle" });

  const start = useCallback(() => {
    setState({ kind: "exporting", percent: 0 });
    // Un avancement qui arrive après la fin n'efface pas le résultat.
    listenExportProgress((percent) =>
      setState((now) =>
        now.kind === "exporting" ? { kind: "exporting", percent } : now,
      ),
    )
      .catch((error) => {
        console.error("fenêtre de fin : avancement illisible", error);
        return () => {};
      })
      .then((stopListening) =>
        exportFinishedVideo()
          .then((fileName) =>
            setState(
              fileName === null
                ? { kind: "cancelled" }
                : { kind: "exported", fileName, openError: null },
            ),
          )
          .catch((error) =>
            setState({ kind: "failed", message: messageOf(error) }),
          )
          .finally(stopListening),
      );
  }, []);

  const cancel = useCallback(() => {
    cancelExport().catch((error) => {
      console.error("fenêtre de fin : annulation impossible", error);
    });
  }, []);

  const open = useCallback(() => {
    openExportedVideo().catch((error) =>
      setState((now) =>
        now.kind === "exported" ? { ...now, openError: messageOf(error) } : now,
      ),
    );
  }, []);

  return { state, start, cancel, open };
}
