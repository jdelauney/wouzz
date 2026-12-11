// Le prompteur : la vue « Écrire » (grande zone de texte, compteur, « Lire ») et la vue « Lire » (texte
// qui défile à la vitesse choisie ; Espace = lecture / pause).
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, elle n'apparaît jamais
// dans une vidéo ; Échap et la croix la ferment après avoir gardé le texte.

import { useCallback, useState } from "react";
import { countWords } from "@/features/prompter/domain/scroll-playback";
import { countCharacters } from "@/features/prompter/domain/text-limit";
import { PrompterReader } from "@/features/prompter/ui/composites/prompter-reader";
import { PrompterTitleBar } from "@/features/prompter/ui/composites/prompter-title-bar";
import { PrompterWriter } from "@/features/prompter/ui/composites/prompter-writer";
import { usePrompterDocument } from "@/features/prompter/ui/containers/use-prompter-document";
import {
  useGlobalToggle,
  usePrompterWindow,
  useSpaceToggle,
} from "@/features/prompter/ui/containers/use-prompter-window";
import { useScrollPlayback } from "@/features/prompter/ui/containers/use-scroll-playback";
import { MAX_TEXT_CHARS } from "@/shared/lib/prompter-api";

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
  const close = usePrompterWindow(document !== null, flush);
  if (document === null) return null;
  const length = countCharacters(document.text);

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
          problem={problem}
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
