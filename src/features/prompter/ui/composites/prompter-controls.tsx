// La barre de commandes de la vue « Lire » : lecture / pause, recommencer, vitesse, taille du texte,
// retour à « Écrire ». À l'arrivée dans la vue, le focus va sur « Lecture » : Espace ou Entrée lance
// aussitôt la lecture, sans souris.

import { useEffect, useRef } from "react";
import { SPEED_RANGE, TEXT_SIZE_RANGE } from "@/shared/lib/prompter-api";
import { Button } from "@/shared/ui/button";

type PrompterControlsProps = {
  speedWpm: number;
  textSize: number;
  isPlaying: boolean;
  isFinished: boolean;
  /** Problème d'enregistrement à dire à la personne, ou `null`. */
  problem: string | null;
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

export function PrompterControls({
  speedWpm,
  textSize,
  isPlaying,
  isFinished,
  problem,
  onToggle,
  onRestart,
  onChangeSpeed,
  onChangeTextSize,
  onWrite,
}: PrompterControlsProps) {
  const playButton = useRef<HTMLButtonElement>(null);
  useEffect(() => playButton.current?.focus(), []);

  return (
    <div className="border-t border-(--filet) bg-(--surface) p-3">
      {problem && (
        <p role="alert" className="mb-2 text-xs text-(--erreur)">
          {problem}
        </p>
      )}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <Button
            ref={playButton}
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
    </div>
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
