import type { TextProblemReason } from "@/shared/lib/captions-api";
import {
  captionProblemMessage,
  MAX_LINES,
} from "../containers/caption-text-check";

interface PhraseRowProps {
  /** Identifie la phrase (jamais sa position : elle change quand des phrases sont retirées). */
  id: number;
  /** L'heure de début lisible (« 01:24 »). */
  time: string;
  /** Le texte en cours de saisie. */
  draft: string;
  /** Pourquoi ce texte ne convient pas, ou `null`. */
  problem: TextProblemReason | null;
  /** La vidéo ne s'ouvre pas : on ne peut plus écouter la phrase. */
  isListenDisabled: boolean;
  /** Un enregistrement est en cours : le texte ne se modifie plus, le temps qu'il finisse. */
  isEditDisabled: boolean;
  onChange: (id: number, text: string) => void;
  /** « Écouter » : le lecteur saute au début de la phrase et la lit. */
  onListen: (id: number) => void;
}

/** L'identifiant du champ d'une phrase : pour y remettre le focus après un refus. */
export function phraseFieldId(id: number): string {
  return `phrase-${id}`;
}

const FIELD_CLASS =
  "w-full resize-none rounded-(--rayon-controle) border border-(--contour) bg-(--fond) px-3 py-2 text-base leading-snug text-(--texte) transition-[border-color] duration-(--duree-rapide) ease-(--courbe-entree) selection:bg-(--accent-doux) selection:text-(--texte) hover:border-(--texte-secondaire) focus-visible:border-(--focus) aria-invalid:border-(--erreur)";

const LISTEN_CLASS =
  "inline-flex h-7 cursor-pointer items-center gap-1 rounded-(--rayon-controle) px-1.5 text-xs text-(--texte-secondaire) transition-colors duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--surface-relevee) hover:text-(--texte) disabled:cursor-not-allowed disabled:opacity-50";

// Une phrase : son heure de début (qui ne change jamais) et son texte modifiable, sur deux lignes au plus.
// Le texte est un champ : React l'affiche toujours comme du texte, jamais comme du balisage.
export function PhraseRow({
  id,
  time,
  draft,
  problem,
  isListenDisabled,
  isEditDisabled,
  onChange,
  onListen,
}: PhraseRowProps) {
  const fieldId = phraseFieldId(id);
  const messageId = `${fieldId}-message`;
  return (
    <li className="grid grid-cols-[4.5rem_minmax(0,1fr)] items-start gap-3">
      <div className="flex flex-col items-start gap-1 pt-2">
        <label
          htmlFor={fieldId}
          className="font-mono text-sm text-(--texte-secondaire) tabular-nums"
        >
          <span className="sr-only">Phrase de</span> {time}
        </label>
        {/* Un bouton à part : cliquer le texte sert à l'éditer, pas à lire. */}
        <button
          type="button"
          disabled={isListenDisabled}
          aria-label={`Écouter la phrase de ${time}`}
          onClick={() => onListen(id)}
          className={LISTEN_CLASS}
        >
          <svg
            width="14"
            height="14"
            viewBox="0 0 14 14"
            fill="currentColor"
            aria-hidden="true"
          >
            <path d="M3 1.5v11l9-5.5z" />
          </svg>
          Écouter
        </button>
      </div>
      <div>
        <textarea
          id={fieldId}
          value={draft}
          rows={MAX_LINES}
          spellCheck={false}
          autoComplete="off"
          disabled={isEditDisabled}
          aria-invalid={problem !== null}
          aria-describedby={problem === null ? undefined : messageId}
          onChange={(event) => onChange(id, event.target.value)}
          className={FIELD_CLASS}
        />
        {problem !== null && (
          <p
            id={messageId}
            role="alert"
            className="mt-1 text-sm text-(--erreur)"
          >
            {captionProblemMessage(problem)}
          </p>
        )}
      </div>
    </li>
  );
}
