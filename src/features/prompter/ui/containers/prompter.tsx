// Le prompteur : la vue « Écrire » (grande zone de texte, compteur, « Lire ») et la vue « Lire » (texte
// qui défile à la vitesse choisie ; Espace = lecture / pause).
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, elle n'apparaît jamais
// dans une vidéo ; Échap et la croix la ferment après avoir gardé le texte.

import { useCallback, useEffect, useState } from "react";
import { PrompterReader } from "@/features/prompter/ui/composites/prompter-reader";
import { PrompterTitleBar } from "@/features/prompter/ui/composites/prompter-title-bar";
import { PrompterWriter } from "@/features/prompter/ui/composites/prompter-writer";
import { usePrompterDocument } from "@/features/prompter/ui/containers/use-prompter-document";
import {
  countWords,
  useScrollPlayback,
} from "@/features/prompter/ui/containers/use-scroll-playback";
import {
  closePrompter,
  listenCloseRequested,
  listenToggleRequested,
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

/** Espace lance ou arrête la lecture ; sur un bouton, c'est le bouton qui réagit (pas de double geste). */
function useSpaceToggle(isActive: boolean, toggle: () => void) {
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
function useGlobalToggle(isActive: boolean, toggle: () => void) {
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

export function Prompter() {
  const { document, problem, changeText, changeSpeed, changeTextSize, flush } =
    usePrompterDocument();
  const [isReading, setIsReading] = useState(false);
  const playback = useScrollPlayback({
    wordCount: countWords(document?.text ?? ""),
    speedWpm: document?.speedWpm ?? 0,
  });
  const { restart, pause, toggle } = playback;
  // `toggle` est le point d'entrée de Lecture / Pause : Espace dans la fenêtre, raccourci global ailleurs.
  useSpaceToggle(isReading, toggle);
  useGlobalToggle(isReading, toggle);
  const startReading = useCallback(() => {
    restart();
    setIsReading(true);
  }, [restart]);
  const stopReading = useCallback(() => {
    pause();
    setIsReading(false);
  }, [pause]);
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
      {isReading ? (
        <PrompterReader
          text={document.text}
          speedWpm={document.speedWpm}
          textSize={document.textSize}
          isPlaying={playback.isPlaying}
          isFinished={playback.isFinished}
          textRef={playback.textRef}
          onToggle={toggle}
          onRestart={restart}
          onChangeSpeed={changeSpeed}
          onChangeTextSize={changeTextSize}
          onWrite={stopReading}
        />
      ) : (
        <PrompterWriter
          text={document.text}
          length={length}
          isAtLimit={length >= MAX_TEXT_CHARS}
          problem={problem}
          onChange={changeText}
          onRead={startReading}
        />
      )}
    </div>
  );
}
