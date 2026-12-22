import { FinishButton } from "../elements/finish-button";
import { FinishGlyph } from "../elements/finish-glyph";

// Les deux messages communs aux travaux de la fenêtre de fin (sous-titres, version sous-titrée,
// export) : l'avancement avec « Annuler », puis le résultat.

interface ProgressNoticeProps {
  /** Le travail en cours, sans points de suspension (« Transcription »). */
  label: string;
  percent: number;
  onCancel: () => void;
}

// Un travail long : une barre de progression (sans annonce à chaque pourcent) et « Annuler ».
export function ProgressNotice({
  label,
  percent,
  onCancel,
}: ProgressNoticeProps) {
  return (
    <div className="mt-4 flex items-center gap-3 rounded-(--rayon-controle) bg-(--surface-relevee) py-2 pr-2 pl-4">
      <span
        aria-hidden="true"
        className="size-5 shrink-0 rounded-full border-2 border-(--filet) border-t-(--accent) [animation:finish-spin_800ms_linear_infinite]"
      />
      <p
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent}
        className="flex-1 text-base text-(--texte)"
      >
        {label}… {percent} %
      </p>
      <FinishButton variant="secondary" onClick={onCancel}>
        Annuler
      </FinishButton>
    </div>
  );
}

interface ResultNoticeProps {
  text: string;
  /** Une seconde ligne sous le texte (le poids d'un export). */
  detail?: string;
  /** Une coche devant le texte : le fichier est là. */
  hasCheck?: boolean;
  /** Un échec : annoncé comme une alerte, avec le pictogramme d'avertissement. */
  isProblem?: boolean;
}

export function ResultNotice({
  text,
  detail,
  hasCheck = false,
  isProblem = false,
}: ResultNoticeProps) {
  return (
    <p
      role={isProblem ? "alert" : "status"}
      className="mt-4 flex items-start gap-2 text-sm text-(--texte-secondaire)"
    >
      {hasCheck && <FinishGlyph name="check" className="size-4" />}
      {isProblem && (
        <FinishGlyph name="alert" className="mt-0.5 size-4 text-(--erreur)" />
      )}
      <span className="min-w-0 wrap-anywhere">
        {text}
        {detail !== undefined && (
          <span className="block font-medium text-(--texte)">{detail}</span>
        )}
      </span>
    </p>
  );
}
