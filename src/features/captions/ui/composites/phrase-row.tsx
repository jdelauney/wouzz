import type { TextProblemReason } from "@/shared/lib/captions-api";
import { captionProblemMessage, MAX_LINES } from "./caption-text-check";

interface PhraseRowProps {
  /** Identifie la phrase (jamais sa position : elle change quand des phrases sont retirées). */
  id: number;
  /** L'heure de début lisible (« 01:24 »). */
  time: string;
  /** Le texte en cours de saisie. */
  draft: string;
  /** Pourquoi ce texte ne convient pas, ou `null`. */
  problem: TextProblemReason | null;
  onChange: (id: number, text: string) => void;
}

/** L'identifiant du champ d'une phrase : pour y remettre le focus après un refus. */
export function phraseFieldId(id: number): string {
  return `phrase-${id}`;
}

const FIELD_CLASS =
  "w-full resize-none rounded-(--rayon-controle) border border-(--contour) bg-(--fond) px-3 py-2 text-base leading-snug text-(--texte) transition-[border-color] duration-(--duree-rapide) ease-(--courbe-entree) selection:bg-(--accent-doux) selection:text-(--texte) hover:border-(--texte-secondaire) focus-visible:border-(--focus) aria-invalid:border-(--erreur)";

// Une phrase : son heure de début (qui ne change jamais) et son texte modifiable, sur deux lignes au plus.
// Le texte est un champ : React l'affiche toujours comme du texte, jamais comme du balisage.
export function PhraseRow({
  id,
  time,
  draft,
  problem,
  onChange,
}: PhraseRowProps) {
  const fieldId = phraseFieldId(id);
  const messageId = `${fieldId}-message`;
  return (
    <li className="grid grid-cols-[4.5rem_minmax(0,1fr)] items-start gap-3">
      <label
        htmlFor={fieldId}
        className="pt-2 font-mono text-sm text-(--texte-secondaire) tabular-nums"
      >
        <span className="sr-only">Phrase de</span> {time}
      </label>
      <div>
        <textarea
          id={fieldId}
          value={draft}
          rows={MAX_LINES}
          spellCheck={false}
          autoComplete="off"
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
