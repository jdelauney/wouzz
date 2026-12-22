import { useCallback, useEffect, useState } from "react";
import {
  cancelExport,
  closeFinishCancellingExport,
  type ExportOutcome,
  exportFinishedVideo,
  listenExportCloseRequested,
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
  const { fileName, weight } = outcome;
  return { kind: "exported", fileName, weight, openError: null };
}

// L'échec d'« Ouvrir » se dit à la place du dernier résultat, sans masquer un export en cours.
function afterOpenFailure(now: VideoExport, message: string): VideoExport {
  if (now.kind === "exporting") return now;
  if (now.kind === "exported") return { ...now, openError: message };
  return { kind: "failed", message };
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

// La question « annuler l'export ? », posée quand le cœur retient une fermeture. Elle n'a de sens que
// pendant l'encodage : un export fini, annulé ou en échec la fait tomber.
function useCloseQuestion(isExporting: boolean) {
  const [isAsked, setIsAsked] = useState(false);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenExportCloseRequested(() => setIsAsked(true))
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch((error) => {
        console.error(
          "fenêtre de fin : question de fermeture illisible",
          error,
        );
      });
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  const forget = useCallback(() => setIsAsked(false), []);
  const cancelAndClose = useCallback(() => {
    closeFinishCancellingExport().catch((error) => {
      console.error("fenêtre de fin : fermeture impossible", error);
    });
  }, []);

  return {
    isAskingToClose: isAsked && isExporting,
    forget,
    cancelAndClose,
  };
}

export function useExport(): VideoExportController {
  const [state, setState] = useState<VideoExport>({ kind: "idle" });
  const [isWaiting, setIsWaiting] = useState(false);
  // Le cœur garde le dernier fichier créé, même après un export annulé ou en échec.
  const [hasExportedFile, setHasExportedFile] = useState(false);
  if (state.kind === "exported" && !hasExportedFile) setHasExportedFile(true);
  const { isAskingToClose, forget, cancelAndClose } = useCloseQuestion(
    state.kind === "exporting",
  );

  const start = useCallback(() => {
    forget();
    setIsWaiting(true);
    runExport(setState).finally(() => {
      setIsWaiting(false);
      forget();
    });
  }, [forget]);

  const cancel = useCallback(() => {
    cancelExport().catch((error) => {
      console.error("fenêtre de fin : annulation impossible", error);
    });
  }, []);

  const open = useCallback(() => {
    openExportedVideo().catch((error) =>
      setState((now) => afterOpenFailure(now, messageOf(error))),
    );
  }, []);

  const isChoosing = isWaiting && state.kind !== "exporting";
  return {
    state,
    hasExportedFile,
    isChoosing,
    start,
    cancel,
    open,
    isAskingToClose,
    keepExporting: forget,
    cancelAndClose,
  };
}
