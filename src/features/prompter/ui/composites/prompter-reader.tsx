// La vue « Lire » du prompteur : le texte en grand, clair sur fond sombre, qui défile sous une ligne de
// lecture placée au tiers haut, et la barre de commandes. Rien ne se décide ici : l'avancée est
// pilotée par `textRef` (le conteneur écrit le décalage à chaque image), chaque geste remonte par un
// rappel. Le texte est affiché comme du texte (jamais interprété comme du balisage).

import { SPEED_RANGE, TEXT_SIZE_RANGE } from "@/shared/lib/prompter-api";
import { Button } from "@/shared/ui/button";

type PrompterReaderProps = {
  text: string;
  speedWpm: number;
  textSize: number;
  isPlaying: boolean;
  isFinished: boolean;
  /** Fonction de référence de l'élément qui défile. */
  textRef: (element: HTMLDivElement | null) => void;
  onToggle: () => void;
  onRestart: () => void;
  onChangeSpeed: (speedWpm: number) => void;
  onChangeTextSize: (textSize: number) => void;
  onWrite: () => void;
};

const CONTROL_CLASS = "h-(--cible) cursor-pointer";
const STEP_CLASS = `${CONTROL_CLASS} w-(--cible) px-0 text-base`;

function playLabel(isPlaying: boolean, isFinished: boolean): string {
  if (isPlaying) return "Pause";
  return isFinished ? "Relire" : "Lecture";
}

export function PrompterReader({
  text,
  speedWpm,
  textSize,
  isPlaying,
  isFinished,
  textRef,
  onToggle,
  onRestart,
  onChangeSpeed,
  onChangeTextSize,
  onWrite,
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
      <div className="flex flex-wrap items-center justify-between gap-3 border-t border-(--filet) bg-(--surface) p-3">
        <div className="flex items-center gap-2">
          <Button
            type="button"
            onClick={onToggle}
            className={`${CONTROL_CLASS} min-w-28 px-5`}
          >
            {playLabel(isPlaying, isFinished)}
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={onRestart}
            className={`${CONTROL_CLASS} px-4`}
          >
            Recommencer
          </Button>
        </div>
        <Stepper
          label="Vitesse"
          valueText={`${speedWpm} mots/min`}
          range={SPEED_RANGE}
          value={speedWpm}
          onChange={onChangeSpeed}
          lessName="Ralentir"
          moreName="Accélérer"
          lessText="−"
          moreText="+"
        />
        <Stepper
          label="Taille"
          valueText={`${textSize} px`}
          range={TEXT_SIZE_RANGE}
          value={textSize}
          onChange={onChangeTextSize}
          lessName="Réduire le texte"
          moreName="Agrandir le texte"
          lessText="A−"
          moreText="A+"
        />
        <Button
          type="button"
          variant="outline"
          onClick={onWrite}
          className={`${CONTROL_CLASS} px-4`}
        >
          Écrire
        </Button>
      </div>
    </main>
  );
}

type StepperProps = {
  label: string;
  valueText: string;
  range: { min: number; max: number; step: number };
  value: number;
  onChange: (value: number) => void;
  lessName: string;
  moreName: string;
  lessText: string;
  moreText: string;
};

/** Un réglage par pas : « − valeur + », boutons inactifs aux bornes. */
function Stepper({
  label,
  valueText,
  range,
  value,
  onChange,
  lessName,
  moreName,
  lessText,
  moreText,
}: StepperProps) {
  return (
    <fieldset aria-label={label} className="flex items-center gap-1">
      <Button
        type="button"
        variant="outline"
        aria-label={lessName}
        disabled={value <= range.min}
        onClick={() => onChange(Math.max(range.min, value - range.step))}
        className={STEP_CLASS}
      >
        {lessText}
      </Button>
      <output className="min-w-24 text-center text-sm tabular-nums">
        {valueText}
      </output>
      <Button
        type="button"
        variant="outline"
        aria-label={moreName}
        disabled={value >= range.max}
        onClick={() => onChange(Math.min(range.max, value + range.step))}
        className={STEP_CLASS}
      >
        {moreText}
      </Button>
    </fieldset>
  );
}
