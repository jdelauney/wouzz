import {
  type CaptionModelState,
  captionModelFailureText,
} from "@/shared/lib/caption-model-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

interface CaptionModelDialogProps {
  state: CaptionModelState;
  onDownload: () => void;
  /** « Annuler » (annonce ou téléchargement) ou « Fermer » (message d'échec). */
  onCancel: () => void;
}

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

function dialogText(state: CaptionModelState): {
  title: string;
  text: string;
} {
  if (state.phase === "failed" && state.problem !== null) {
    return captionModelFailureText(state.problem, state.origin);
  }
  if (state.phase === "downloading") {
    return {
      title: "Téléchargement du modèle…",
      text: `Wouzz télécharge le modèle des sous-titres (environ ${state.sizeMegabytes} Mo). Vous pouvez continuer à travailler.`,
    };
  }
  return {
    title: "Télécharger le modèle des sous-titres ?",
    text: `Pour écrire les sous-titres sur votre PC, Wouzz télécharge une seule fois un modèle de transcription (environ ${state.sizeMegabytes} Mo). Ensuite, tout fonctionne sans Internet. Aucune donnée de votre part n'est envoyée.`,
  };
}

function ProgressBar({ percent }: { percent: number }) {
  return (
    <div className="flex items-center gap-3">
      <div
        role="progressbar"
        aria-label="Téléchargement du modèle"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent}
        className="h-2 flex-1 overflow-hidden rounded-full bg-(--filet)"
      >
        <div
          className="h-full rounded-full bg-(--accent)"
          style={{ width: `${percent}%` }}
        />
      </div>
      <span className="w-10 text-right text-sm tabular-nums">{percent} %</span>
    </div>
  );
}

// Présentation seule : « titre, texte, [avancement], boutons à droite », comme les autres boîtes de
// dialogue de Wouzz. Annonce : « Télécharger » (focus) et « Annuler » ; téléchargement : « Annuler » ;
// échec : « Fermer ». Échap vaut « Annuler » ou « Fermer » (géré par l'écran qui l'emploie).
export function CaptionModelDialog({
  state,
  onDownload,
  onCancel,
}: CaptionModelDialogProps) {
  const { title, text } = dialogText(state);
  const isFailed = state.phase === "failed";
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="caption-model-title"
      aria-describedby="caption-model-text"
      className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <h1
        id="caption-model-title"
        className="text-lg leading-tight font-semibold"
      >
        {title}
      </h1>
      <p
        id="caption-model-text"
        className="text-sm leading-normal text-(--texte-secondaire)"
      >
        {text}
      </p>
      {state.phase === "downloading" && <ProgressBar percent={state.percent} />}
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          type="button"
          variant={isFailed ? "default" : "ghost"}
          autoFocus={isFailed}
          onClick={onCancel}
          className={BUTTON_CLASSES}
        >
          {isFailed ? "Fermer" : "Annuler"}
        </Button>
        {state.phase === "ask" && (
          <Button
            type="button"
            autoFocus
            onClick={onDownload}
            className={BUTTON_CLASSES}
          >
            Télécharger
          </Button>
        )}
      </div>
    </div>
  );
}
