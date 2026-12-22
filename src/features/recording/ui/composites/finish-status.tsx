import type { CaptionStatus, FinishedVideo } from "@/shared/lib/finish-api";
import { FinishButton } from "../elements/finish-button";
import { FinishGlyph } from "../elements/finish-glyph";
import type { SubtitledVersion } from "./subtitled-version";
import type { VideoExport } from "./video-export";

const DETAIL_VALUE = "font-mono text-sm font-medium text-(--texte)";

interface FinishStatusProps {
  video: FinishedVideo;
}

// Ce que la vidéo dit d'elle-même sous le nom : la finalisation en cours, ou sa durée et son
// dossier, et par-dessus « introuvable » quand elle a disparu (la durée et le dossier restent).
export function FinishStatus({ video }: FinishStatusProps) {
  if (video.state === "finalizing") {
    return <FinalizingNotice duration={video.duration} />;
  }
  return (
    <>
      <FinishDetails duration={video.duration} />
      {video.state === "missing" && <MissingNotice fileName={video.fileName} />}
    </>
  );
}

interface FinishDetailsProps {
  duration: string;
}

// La durée et le dossier, en petit sous le nom (la vidéo est prête, ou introuvable).
export function FinishDetails({ duration }: FinishDetailsProps) {
  return (
    <ul className="mt-4 flex flex-wrap gap-x-4 gap-y-1 p-0 text-sm text-(--texte-secondaire)">
      <li>
        Durée <b className={DETAIL_VALUE}>{duration}</b>
      </li>
      <li>
        Dossier <b className={DETAIL_VALUE}>Vidéos\Wouzz</b>
      </li>
    </ul>
  );
}

interface FinalizingNoticeProps {
  duration: string;
}

// « Finalisation de la vidéo… » : l'encodeur ferme le fichier ; les boutons s'activent après.
export function FinalizingNotice({ duration }: FinalizingNoticeProps) {
  return (
    <div
      role="status"
      className="mt-4 flex items-center gap-3 rounded-(--rayon-controle) bg-(--surface-relevee) px-4 py-3"
    >
      <span
        aria-hidden="true"
        className="size-5 shrink-0 rounded-full border-2 border-(--filet) border-t-(--accent) [animation:finish-spin_800ms_linear_infinite]"
      />
      <p>
        Finalisation de la vidéo…
        <small className="block text-sm text-(--texte-secondaire)">
          {duration} enregistrées. Les boutons s'activent dès qu'elle est prête.
        </small>
      </p>
    </div>
  );
}

interface CaptionsNoticeProps {
  status: CaptionStatus | null;
  onCancel: () => void;
}

// Les sous-titres de la vidéo, sous son nom : « Transcription… 45 % » avec « Annuler », puis le résultat.
// Sans parole ou en cas d'échec, la vidéo reste intacte : le texte le dit, sans fichier de sous-titres.
export function CaptionsNotice({ status, onCancel }: CaptionsNoticeProps) {
  switch (status?.kind) {
    case "transcribing":
      return (
        <TranscribingNotice percent={status.percent} onCancel={onCancel} />
      );
    case "created":
      return <CaptionsResult text="Sous-titres créés" hasCheck />;
    case "cancelled":
      return <CaptionsResult text="Transcription annulée" />;
    case "no-speech":
      return <CaptionsResult text="Aucune parole détectée" />;
    case "failed":
      return (
        <CaptionsResult
          text="Les sous-titres n'ont pas pu être créés. La vidéo est intacte."
          isProblem
        />
      );
    case "write-failed":
      return (
        <CaptionsResult
          text="Le fichier de sous-titres n'a pas pu être écrit (disque plein ?). La vidéo est intacte."
          isProblem
        />
      );
    default:
      return null;
  }
}

interface TranscribingNoticeProps {
  percent: number;
  onCancel: () => void;
}

function TranscribingNotice({ percent, onCancel }: TranscribingNoticeProps) {
  return (
    <ProgressNotice
      label="Transcription"
      percent={percent}
      onCancel={onCancel}
    />
  );
}

interface SubtitledNoticeProps {
  version: SubtitledVersion;
  onCancel: () => void;
}

// La version sous-titrée sous les sous-titres : « Version sous-titrée… 45 % » avec « Annuler », puis le
// résultat (ou le refus du cœur, en rouge, avec sa piste). La vidéo d'origine reste intacte dans tous les cas.
export function SubtitledNotice({ version, onCancel }: SubtitledNoticeProps) {
  switch (version.kind) {
    case "creating":
      return <CreatingNotice percent={version.percent} onCancel={onCancel} />;
    case "created":
      return version.openError === null ? (
        <CaptionsResult text="Version sous-titrée créée" hasCheck />
      ) : (
        <CaptionsResult text={version.openError} isProblem />
      );
    case "cancelled":
      return (
        <CaptionsResult text="Création de la version sous-titrée annulée. La vidéo est intacte." />
      );
    case "failed":
      return <CaptionsResult text={version.message} isProblem />;
    default:
      return null;
  }
}

interface CreatingNoticeProps {
  percent: number;
  onCancel: () => void;
}

function CreatingNotice({ percent, onCancel }: CreatingNoticeProps) {
  return (
    <ProgressNotice
      label="Version sous-titrée"
      percent={percent}
      onCancel={onCancel}
    />
  );
}

interface ExportNoticeProps {
  state: VideoExport;
  onCancel: () => void;
}

// L'export : « Export YouTube… 45 % » avec « Annuler », puis le résultat ; la vidéo reste intacte.
export function ExportNotice({ state, onCancel }: ExportNoticeProps) {
  switch (state.kind) {
    case "exporting":
      return (
        <ProgressNotice
          label={`Export ${state.profile}`}
          percent={state.percent}
          onCancel={onCancel}
        />
      );
    case "exported":
      return state.openError === null ? (
        <CaptionsResult
          text={`Vidéo exportée : « ${state.fileName} »`}
          hasCheck
        />
      ) : (
        <CaptionsResult text={state.openError} isProblem />
      );
    case "cancelled":
      return <CaptionsResult text="Export annulé. La vidéo est intacte." />;
    case "failed":
      return <CaptionsResult text={state.message} isProblem />;
    default:
      return null;
  }
}

interface ProgressNoticeProps {
  /** Le travail en cours, sans points de suspension (« Transcription »). */
  label: string;
  percent: number;
  onCancel: () => void;
}

// Un travail long : une barre de progression (sans annonce à chaque pourcent) et « Annuler ».
function ProgressNotice({ label, percent, onCancel }: ProgressNoticeProps) {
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

interface CaptionsResultProps {
  text: string;
  /** Une coche devant le texte : le `.srt` est là. */
  hasCheck?: boolean;
  /** Un échec : annoncé comme une alerte, avec le pictogramme d'avertissement. */
  isProblem?: boolean;
}

function CaptionsResult({
  text,
  hasCheck = false,
  isProblem = false,
}: CaptionsResultProps) {
  return (
    <p
      role={isProblem ? "alert" : "status"}
      className="mt-4 flex items-start gap-2 text-sm text-(--texte-secondaire)"
    >
      {hasCheck && <FinishGlyph name="check" className="size-4" />}
      {isProblem && (
        <FinishGlyph name="alert" className="mt-0.5 size-4 text-(--erreur)" />
      )}
      <span className="min-w-0 wrap-anywhere">{text}</span>
    </p>
  );
}

interface MissingNoticeProps {
  fileName: string;
}

// La vidéo a été déplacée ou supprimée depuis l'arrêt : pas de chemin du système, seulement le nom.
export function MissingNotice({ fileName }: MissingNoticeProps) {
  return (
    <div
      role="alert"
      className="mt-4 flex gap-3 rounded-(--rayon-controle) bg-(--erreur-fond) px-4 py-3 text-sm text-(--texte)"
    >
      <FinishGlyph
        name="warning"
        className="mt-0.5 size-[1.125rem] text-(--erreur)"
      />
      <div>
        <strong className="block text-base">Vidéo introuvable</strong>
        <p className="mt-1">
          « {fileName} » n'est plus dans Vidéos\Wouzz : elle a été déplacée ou
          supprimée. Wouzz ne peut plus l'ouvrir ni la renommer.
        </p>
      </div>
    </div>
  );
}

interface ActionErrorProps {
  message: string;
}

// Une action a échoué (Windows a refusé) : le message du cœur, en rouge sous les boutons.
export function ActionError({ message }: ActionErrorProps) {
  return (
    <p
      role="alert"
      className="mt-3 flex items-start gap-2 text-sm font-medium text-(--erreur) [animation:finish-message_var(--duree-moyenne)_var(--courbe-entree)]"
    >
      <FinishGlyph name="alert" className="mt-0.5 size-4" />
      <span>{message}</span>
    </p>
  );
}
