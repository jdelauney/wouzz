// Les liens de la fenêtre du prompteur avec le reste : prévenir le cœur quand le contenu est là,
// fermer (Échap, croix, Alt + F4) une fois le texte gardé, Espace et raccourci global pour lire.

import { useCallback, useEffect } from "react";
import {
  closePrompter,
  listenCloseRequested,
  listenToggleRequested,
} from "@/shared/lib/prompter-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";

export function logFailure(what: string) {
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

/** Espace lance ou arrête la lecture ; sur un bouton, c'est le bouton qui réagit (pas de double geste). */
export function useSpaceToggle(isActive: boolean, toggle: () => void) {
  useEffect(() => {
    if (!isActive) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== " " || event.target instanceof HTMLButtonElement)
        return;
      event.preventDefault();
      toggle();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isActive, toggle]);
}

/** Le raccourci global lance ou arrête la lecture ; dans la vue « Écrire », il est ignoré. */
export function useGlobalToggle(isActive: boolean, toggle: () => void) {
  useEffect(() => {
    if (!isActive) return;
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenToggleRequested(toggle)
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch(logFailure("raccourci de lecture non écouté"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, [isActive, toggle]);
}

/**
 * Ouverture et fermeture de la fenêtre. Rend `close` : garde le texte d'abord, puis ferme ; si
 * l'écriture échoue, la fenêtre reste ouverte pour que la personne voie le message et garde son texte.
 */
export function usePrompterWindow(
  isReady: boolean,
  flush: () => Promise<boolean>,
) {
  const close = useCallback(() => {
    flush()
      .then((isSaved) => (isSaved ? closePrompter() : undefined))
      .catch(logFailure("fermeture impossible"));
  }, [flush]);
  useWindowEvents(isReady, close);
  return close;
}
