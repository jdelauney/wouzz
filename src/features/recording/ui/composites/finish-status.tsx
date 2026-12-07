import type { FinishedVideo } from "@/shared/lib/finish-api";
import { FinishGlyph } from "../elements/finish-glyph";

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
