// La fenêtre « caption-model » : annonce le téléchargement du modèle des sous-titres et sa taille,
// montre l'avancement, puis le message d'un échec. Fenêtre de contrôle : le cœur la protège de la
// capture avant de la montrer (jamais dans la vidéo). Rien ne se télécharge avant « Télécharger ».

import { useEffect, useState } from "react";
import {
  type CaptionModelState,
  cancelCaptionModel,
  fetchCaptionModelState,
  listenCaptionModelState,
  startCaptionModelDownload,
} from "@/shared/lib/caption-model-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { CaptionModelDialog } from "../composites/caption-model-dialog";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`modèle des sous-titres : ${what}`, error);
}

/** L'état du cœur : écouté d'abord, lu ensuite, pour ne manquer aucun changement. */
function useCaptionModelState(): CaptionModelState | null {
  const [state, setState] = useState<CaptionModelState | null>(null);
  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenCaptionModelState(setState)
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return fetchCaptionModelState().then((fetched) => {
          if (!isCancelled && fetched !== null) setState(fetched);
        });
      })
      .catch(logFailure("état introuvable"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);
  return state;
}

/** Le cœur montre la fenêtre une fois son texte affiché : jamais de fenêtre vide. */
function useNotifyReady(isReady: boolean) {
  useEffect(() => {
    if (!isReady) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [isReady]);
}

function useEscapeToCancel(cancel: () => void) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") cancel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [cancel]);
}

export function CaptionModelWindow() {
  const state = useCaptionModelState();
  useNotifyReady(state !== null);
  const cancel = () => {
    cancelCaptionModel().catch(logFailure("annulation impossible"));
  };
  useEscapeToCancel(cancel);
  if (state === null) return null;
  return (
    <main className="grid h-screen w-screen place-items-center">
      <CaptionModelDialog
        state={state}
        onDownload={() => {
          startCaptionModelDownload().catch(logFailure("lancement impossible"));
        }}
        onCancel={cancel}
      />
    </main>
  );
}
