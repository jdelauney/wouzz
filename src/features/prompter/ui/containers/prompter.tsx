// Le prompteur : la vue « Écrire » (grande zone de texte, compteur, « Lire ») et la vue « Lire » (le
// texte qui défile à la vitesse choisie, avec les effets réglés dans les Réglages ; Espace = lecture /
// pause). Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, elle n'apparaît
// jamais dans une vidéo ; la croix, Alt + F4 et Échap la ferment après avoir gardé le texte.

import { useCallback, useEffect, useState } from "react";
import { countCharacters } from "@/features/prompter/domain/text-limit";
import { PrompterTitleBar } from "@/features/prompter/ui/composites/prompter-title-bar";
import { PrompterWriter } from "@/features/prompter/ui/composites/prompter-writer";
import { PrompterReading } from "@/features/prompter/ui/containers/prompter-reading";
import { usePrompterDocument } from "@/features/prompter/ui/containers/use-prompter-document";
import { usePrompterPreferences } from "@/features/prompter/ui/containers/use-prompter-preferences";
import {
  usePrompterFullscreen,
  usePrompterWindow,
} from "@/features/prompter/ui/containers/use-prompter-window";
import "@/features/prompter/ui/prompter.css";
import { MAX_TEXT_CHARS } from "@/shared/lib/prompter-api";

const PREFERENCES_PROBLEM =
  "Les réglages n'ont pas pu être enregistrés. Ils restent appliqués ici.";

export function Prompter() {
  const {
    document,
    problem,
    changeText,
    changeProgress,
    registerProgressSource,
    flush: flushDocument,
  } = usePrompterDocument();
  const preferences = usePrompterPreferences();
  const { flush: flushPreferences } = preferences;
  const [isReading, setIsReading] = useState(false);
  const [isControlsOpen, setIsControlsOpen] = useState(false);
  const { isFullscreen, toggleFullscreen, fullscreenProblem } =
    usePrompterFullscreen();

  // Fond de la page transparent, dans cette fenêtre seulement.
  useEffect(() => {
    window.document.documentElement.dataset.prompterWindow = "";
    return () => {
      delete window.document.documentElement.dataset.prompterWindow;
    };
  }, []);

  // Fermer garde le texte, la position et les réglages, les deux écritures en même temps. Un réglage qui
  // ne s'écrit pas n'empêche pas de fermer : seul le texte, lui, retient la fenêtre.
  const flush = useCallback(async () => {
    const [, isTextSaved] = await Promise.all([
      flushPreferences(),
      flushDocument(),
    ]);
    return isTextSaved;
  }, [flushDocument, flushPreferences]);

  const isReady = document !== null && preferences.preferences !== null;
  // Échap sort d'abord du plein écran, puis ferme la barre de commandes, puis ferme la fenêtre.
  const close = usePrompterWindow(isReady, flush, (closeWindow) => {
    if (isFullscreen) toggleFullscreen();
    else if (isReading && isControlsOpen) setIsControlsOpen(false);
    else closeWindow();
  });

  const stopReading = useCallback(() => {
    if (isFullscreen) toggleFullscreen();
    setIsControlsOpen(false);
    setIsReading(false);
  }, [isFullscreen, toggleFullscreen]);

  if (document === null || preferences.preferences === null) return null;

  if (isReading) {
    return (
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Prompteur"
        className="h-screen w-screen overflow-hidden text-(--texte)"
      >
        <PrompterReading
          text={document.text}
          progress={document.progress}
          preferences={preferences.preferences}
          onChangePreferences={preferences.update}
          onChangeProgress={changeProgress}
          registerProgressSource={registerProgressSource}
          problem={
            problem ??
            (preferences.saveFailed ? PREFERENCES_PROBLEM : fullscreenProblem)
          }
          isControlsOpen={isControlsOpen}
          onChangeControlsOpen={setIsControlsOpen}
          isFullscreen={isFullscreen}
          onToggleFullscreen={toggleFullscreen}
          onClose={close}
          onWrite={stopReading}
        />
      </div>
    );
  }

  const length = countCharacters(document.text);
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
        onRead={() => setIsReading(true)}
      />
    </div>
  );
}
