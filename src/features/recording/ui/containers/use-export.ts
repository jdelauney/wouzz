import { useCallback, useState } from "react";
import {
  cancelExport,
  type ExportOutcome,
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

// Le choix refermé ne change rien : le résultat d'un export précédent reste affiché.
function stateAfter(outcome: ExportOutcome, before: VideoExport): VideoExport {
  if (outcome.kind === "dismissed") return before;
  if (outcome.kind === "cancelled") return { kind: "cancelled" };
  return { kind: "exported", fileName: outcome.fileName, openError: null };
}

// Demande le choix puis suit l'export. L'écoute se pose avant le départ : un avancement annoncé tout
// de suite n'est pas manqué. Un avancement qui arrive après la fin n'efface pas le résultat.
async function runExport(
  setState: (change: (now: VideoExport) => VideoExport) => void,
): Promise<void> {
  let isOver = false;
  const stopListening = await listenExportProgress(({ profile, percent }) => {
    if (!isOver) setState(() => ({ kind: "exporting", profile, percent }));
  }).catch((error) => {
    console.error("fenêtre de fin : avancement illisible", error);
    return () => {};
  });
  try {
    const outcome = await exportFinishedVideo();
    isOver = true;
    setState((now) => stateAfter(outcome, now));
  } catch (error) {
    isOver = true;
    setState(() => ({ kind: "failed", message: messageOf(error) }));
  } finally {
    stopListening();
  }
}

export function useExport(): VideoExportController {
  const [state, setState] = useState<VideoExport>({ kind: "idle" });
  const [isWaiting, setIsWaiting] = useState(false);

  const start = useCallback(() => {
    setIsWaiting(true);
    runExport(setState).finally(() => setIsWaiting(false));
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

  const isChoosing = isWaiting && state.kind !== "exporting";
  return { state, isChoosing, start, cancel, open };
}
