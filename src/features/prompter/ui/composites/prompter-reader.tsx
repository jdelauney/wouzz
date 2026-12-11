// La zone de lecture du prompteur : le texte qui défile sous la ligne de repère, centré dans la hauteur
// disponible, sur le fond choisi dans les réglages. Rien ne se décide ici : le conteneur donne
// l'état de lecture, la molette remonte par un rappel.
// Le texte est affiché comme du texte (jamais interprété comme du balisage HTML).

import type { Ref, WheelEventHandler } from "react";
import { backgroundPaint } from "@/features/prompter/domain/geometry";
import type { Document } from "@/features/prompter/domain/markdown-types";
import type { Cursor } from "@/features/prompter/domain/playback-cursor";
import { Countdown } from "@/features/prompter/ui/composites/countdown";
import { Teleprompter } from "@/features/prompter/ui/composites/teleprompter";
import type {
  PrompterAppearance,
  PrompterPlayback,
} from "@/shared/lib/prompter-preferences-api";

type PrompterReaderProps = {
  doc: Document;
  appearance: PrompterAppearance;
  playback: PrompterPlayback;
  cursor: Cursor;
  /** Hauteur de la zone de lecture, mesurée par le conteneur (0 : pas encore). */
  availableHeight: number;
  /** Le compte à rebours de départ est en cours. */
  isCountingDown: boolean;
  onCountdownDone: () => void;
  onWheel: WheelEventHandler<HTMLElement>;
  /** La zone elle-même : le conteneur la mesure et lui rend le focus (les touches marchent sans bouton). */
  zoneRef: Ref<HTMLElement>;
};

export function PrompterReader({
  doc,
  appearance,
  playback,
  cursor,
  availableHeight,
  isCountingDown,
  onCountdownDone,
  onWheel,
  zoneRef,
}: PrompterReaderProps) {
  // Le fond est posé sur la zone de lecture ET sur ses deux marges (et non sur un seul parent) : une
  // couleur avec transparence ne se superpose ainsi jamais à elle-même.
  const filler = {
    backgroundColor: backgroundPaint(
      appearance.background,
      appearance.backgroundOpacity,
    ),
  };
  return (
    <section
      ref={zoneRef}
      aria-label="Texte à lire"
      tabIndex={-1}
      onWheel={onWheel}
      className="relative grid min-h-0 flex-1 grid-rows-[1fr_auto_1fr] overflow-hidden outline-none"
    >
      <div aria-hidden="true" style={filler} />
      <Teleprompter
        doc={doc}
        appearance={appearance}
        playback={playback}
        cursor={cursor}
        availableHeight={availableHeight}
      />
      <div aria-hidden="true" style={filler} />
      {isCountingDown && (
        <Countdown seconds={playback.countdownSec} onDone={onCountdownDone} />
      )}
    </section>
  );
}
