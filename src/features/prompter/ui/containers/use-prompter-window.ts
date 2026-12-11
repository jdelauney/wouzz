// Les liens de la fenêtre du prompteur avec le reste : prévenir le cœur quand le contenu est là,
// fermer (Échap, croix, Alt + F4) une fois le texte gardé, plein écran, raccourcis globaux.

import { useCallback, useEffect, useRef, useState } from "react";
import {
  closePrompter,
  listenCloseRequested,
  listenRestartRequested,
  listenToggleRequested,
  togglePrompterFullscreen,
} from "@/shared/lib/prompter-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";

const FULLSCREEN_PROBLEM = "Le plein écran n'a pas pu changer.";

export function logFailure(what: string) {
  return (error: unknown) => console.error(`prompteur : ${what}`, error);
}

/** Souscrit à un événement du cœur et rend la main proprement, même si la fenêtre se démonte avant. */
function useCoreEvent(
  isActive: boolean,
  listen: (onRequested: () => void) => Promise<() => void>,
  onRequested: () => void,
  failure: string,
) {
  // L'écoute ne dépend pas du rappel : sans cela, elle se rebrancherait à chaque rendu et un
  // événement arrivé entre-temps serait perdu (le cœur ne le rejoue pas).
  const handler = useRef(onRequested);
  handler.current = onRequested;
  useEffect(() => {
    if (!isActive) return;
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listen(() => handler.current())
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch(logFailure(failure));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, [isActive, listen, failure]);
}

/** Le raccourci global « lire ou mettre en pause » ; dans la vue « Écrire », il est ignoré. */
export function useGlobalToggle(isActive: boolean, toggle: () => void) {
  useCoreEvent(
    isActive,
    listenToggleRequested,
    toggle,
    "raccourci de lecture non écouté",
  );
}

/** Le raccourci global « revenir au début » ; dans la vue « Écrire », il est ignoré. */
export function useGlobalRestart(isActive: boolean, restart: () => void) {
  useCoreEvent(
    isActive,
    listenRestartRequested,
    restart,
    "raccourci de retour au début non écouté",
  );
}

/** Prévient le cœur quand le contenu est là, appelle `onEscape` à Échap, ferme à la demande du cœur (Alt + F4). */
function useWindowEvents(
  isReady: boolean,
  close: () => void,
  onEscape: () => void,
) {
  useEffect(() => {
    if (!isReady) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [isReady]);

  const escapeHandler = useRef(onEscape);
  escapeHandler.current = onEscape;
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") escapeHandler.current();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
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
      stopListening?.();
    };
  }, [close]);
}

/**
 * Ouverture et fermeture de la fenêtre. Rend `close` : garde le texte d'abord, puis ferme ; si
 * l'écriture échoue, la fenêtre reste ouverte pour que la personne voie le message et garde son texte.
 * `onEscape` décide de ce que fait Échap (sortir du plein écran, fermer la barre, fermer la fenêtre).
 */
export function usePrompterWindow(
  isReady: boolean,
  flush: () => Promise<boolean>,
  onEscape: (close: () => void) => void,
) {
  const close = useCallback(() => {
    flush()
      .then((isSaved) => (isSaved ? closePrompter() : undefined))
      .catch(logFailure("fermeture impossible"));
  }, [flush]);
  useWindowEvents(isReady, close, () => onEscape(close));
  return close;
}

/** Le plein écran de la fenêtre ; l'état vient du cœur, qui reste seul à le changer. */
export function usePrompterFullscreen() {
  const [isFullscreen, setIsFullscreen] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const toggle = useCallback(() => {
    togglePrompterFullscreen()
      .then((next) => {
        setProblem(null);
        setIsFullscreen(next);
      })
      .catch((error) => {
        logFailure("plein écran impossible")(error);
        setProblem(FULLSCREEN_PROBLEM);
      });
  }, []);
  return { isFullscreen, toggleFullscreen: toggle, fullscreenProblem: problem };
}
