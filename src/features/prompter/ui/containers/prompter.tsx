// Le prompteur : la vue « Écrire » (grande zone de texte, compteur, « Lire »). La vue « Lire » vient
// avec la tâche suivante : tant qu'elle n'existe pas, « Lire » reste inactif.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, elle n'apparaît jamais
// dans une vidéo ; Échap et la croix la ferment après avoir gardé le texte.

import { useCallback, useEffect } from "react";
import { PrompterTitleBar } from "@/features/prompter/ui/composites/prompter-title-bar";
import { PrompterWriter } from "@/features/prompter/ui/composites/prompter-writer";
import { usePrompterDocument } from "@/features/prompter/ui/containers/use-prompter-document";
import {
  closePrompter,
  listenCloseRequested,
  MAX_TEXT_CHARS,
} from "@/shared/lib/prompter-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";

function logFailure(what: string) {
  return (error: unknown) => console.error(`prompteur : ${what}`, error);
}

/** Prévient le cœur quand le contenu est là, ferme à Échap et à la demande du cœur (Alt + F4). */
function useWindowEvents(isReady: boolean, close: () => void) {
  useEffect(() => {
    if (!isReady) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [isReady]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    window.addEventListener("keydown", onKeyDown);
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenCloseRequested(close)
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch(logFailure("demande de fermeture non écoutée"));
    return () => {
      isCancelled = true;
      window.removeEventListener("keydown", onKeyDown);
      stopListening?.();
    };
  }, [close]);
}

export function Prompter() {
  const { document, problem, changeText, flush } = usePrompterDocument();
  const close = useCallback(() => {
    // Le texte d'abord ; la fenêtre se ferme même si l'écriture échoue (le message a été montré).
    flush().then(closePrompter).catch(logFailure("fermeture impossible"));
  }, [flush]);
  useWindowEvents(document !== null, close);
  if (document === null) return null;
  const length = Array.from(document.text).length;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Prompteur"
      className="grid h-screen w-screen grid-rows-[auto_minmax(0,1fr)] overflow-hidden rounded-(--rayon-carte) border border-(--filet) bg-(--fond) text-(--texte)"
    >
      <PrompterTitleBar onClose={close} />
      <PrompterWriter
        text={document.text}
        length={length}
        isAtLimit={length >= MAX_TEXT_CHARS}
        problem={problem}
        onChange={changeText}
      />
    </div>
  );
}
