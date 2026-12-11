// Le champ « Police » : un nom de police écrit librement, avec des suggestions (celles du prompteur et
// les polices de Windows). Un nom de police absent du PC est accepté : le texte du prompteur et l'aperçu
// montrent alors la police de repli du système. Validé à Entrée ou à la perte du focus. Présentation seule.

import { useId, useState } from "react";

type FontFieldProps = {
  label: string;
  value: string;
  suggestions: readonly string[];
  onCommit: (value: string) => void;
};

const MAX_FONT_CHARS = 100;
const FORBIDDEN_CHARS = /[;{}<>]/;

function isAcceptable(text: string): boolean {
  return (
    text.trim() !== "" &&
    text.length <= MAX_FONT_CHARS &&
    !FORBIDDEN_CHARS.test(text) &&
    // biome-ignore lint/suspicious/noControlCharactersInRegex: on refuse justement les caractères de contrôle
    !/[\u0000-\u001f\u007f]/.test(text)
  );
}

export function FontField({
  label,
  value,
  suggestions,
  onCommit,
}: FontFieldProps) {
  const id = useId();
  const listId = `${id}-list`;
  const errorId = `${id}-error`;
  const [draft, setDraft] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const commitDraft = () => {
    if (draft === null) return;
    const isOk = isAcceptable(draft);
    setError(isOk ? null : "Nom de police non valide");
    if (isOk && draft !== value) onCommit(draft);
    setDraft(null);
  };

  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-start gap-4">
      <label htmlFor={id} className="pt-2.5 text-sm text-(--texte)">
        {label}
      </label>
      <div className="min-w-0">
        <input
          id={id}
          type="text"
          list={listId}
          value={draft ?? value}
          style={{ fontFamily: `"${draft ?? value}", sans-serif` }}
          aria-invalid={error !== null}
          aria-describedby={error ? errorId : undefined}
          onChange={(event) => {
            setDraft(event.target.value);
            setError(null);
          }}
          onKeyDown={(event) => {
            if (event.key === "Enter") commitDraft();
            else if (event.key === "Escape" && draft !== null) {
              event.stopPropagation();
              setDraft(null);
            }
          }}
          onBlur={commitDraft}
          className="h-(--cible) w-full max-w-72 rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-3 text-sm text-(--texte) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
        />
        <datalist id={listId}>
          {suggestions.map((font) => (
            <option key={font} value={font} />
          ))}
        </datalist>
        {error && (
          <p id={errorId} role="alert" className="mt-1 text-xs text-(--erreur)">
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
