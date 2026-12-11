// La vue « Lire » du prompteur : le texte en grand, clair sur fond sombre, qui défile sous une ligne de
// lecture placée au tiers haut, et la barre de commandes. Rien ne se décide ici : l'avancée est
// pilotée par `textRef` (le conteneur écrit le décalage à chaque image), chaque geste remonte par un
// rappel. Le texte est affiché comme du texte (jamais interprété comme du balisage).

import { PrompterControls } from "@/features/prompter/ui/composites/prompter-controls";

type PrompterReaderProps = {
  text: string;
  speedWpm: number;
  textSize: number;
  isPlaying: boolean;
  isFinished: boolean;
  problem: string | null;
  /** Fonction de référence de l'élément qui défile. */
  textRef: (element: HTMLDivElement | null) => void;
  onToggle: () => void;
  onRestart: () => void;
  onChangeSpeed: (speedWpm: number) => void;
  onChangeTextSize: (textSize: number) => void;
  onWrite: () => void;
};

export function PrompterReader({
  text,
  textSize,
  textRef,
  ...controls
}: PrompterReaderProps) {
  return (
    <main className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto]">
      <section
        aria-label="Texte à lire"
        className="relative overflow-hidden bg-neutral-950 text-neutral-50"
      >
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-[33%] z-10 border-t border-dashed border-neutral-50/40"
        />
        <div
          ref={textRef}
          style={{ fontSize: textSize }}
          className="absolute inset-x-0 top-[33%] px-8 leading-snug break-words whitespace-pre-wrap will-change-transform"
        >
          {text}
        </div>
      </section>
      <PrompterControls textSize={textSize} {...controls} />
    </main>
  );
}
