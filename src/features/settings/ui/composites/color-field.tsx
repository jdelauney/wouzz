// Un champ de couleur des Réglages : la pastille du sélecteur de Windows et la valeur écrite (« #0a0a0a »,
// « rgb(…) »). Le sélecteur change la couleur aussitôt ; le texte se valide à Entrée ou à la perte du
// focus, et refuse une valeur vide, trop longue ou qui contient `;{}<>` (le cœur applique la même règle).
// Présentation seule : la valeur et le callback viennent de la section.

import { useId, useState } from "react";

type ColorFieldProps = {
  label: string;
  value: string;
  onCommit: (value: string) => void;
};

const MAX_COLOR_CHARS = 64;
const FORBIDDEN_CHARS = /[;{}<>]/;
const HEX_COLOR = /^#[0-9a-f]{6}$/i;
const HEX_WITH_ALPHA = /^#[0-9a-f]{8}$/i;
const FALLBACK_SWATCH = "#000000";

/** Les mêmes règles que le cœur : le message ici est un confort, le refus du cœur fait foi. */
function isAcceptable(text: string): boolean {
  return (
    text.trim() !== "" &&
    text.length <= MAX_COLOR_CHARS &&
    !FORBIDDEN_CHARS.test(text) &&
    // biome-ignore lint/suspicious/noControlCharactersInRegex: on refuse justement les caractères de contrôle
    !/[\u0000-\u001f\u007f]/.test(text)
  );
}

/** La pastille ne montre que `#rrggbb` : une couleur écrite autrement laisse la pastille neutre. */
function swatchOf(value: string): string {
  if (HEX_COLOR.test(value)) return value;
  return HEX_WITH_ALPHA.test(value) ? value.slice(0, 7) : FALLBACK_SWATCH;
}

export function ColorField({ label, value, onCommit }: ColorFieldProps) {
  const id = useId();
  const errorId = `${id}-error`;
  const [draft, setDraft] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const commitDraft = () => {
    if (draft === null) return;
    const isOk = isAcceptable(draft);
    setError(isOk ? null : "Couleur non valide");
    if (isOk && draft !== value) onCommit(draft);
    setDraft(null);
  };

  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-start gap-4">
      <label htmlFor={id} className="pt-2.5 text-sm text-(--texte)">
        {label}
      </label>
      <div className="min-w-0">
        <div className="flex items-center gap-2">
          <input
            type="color"
            aria-label={`${label} (sélecteur)`}
            value={swatchOf(value)}
            onChange={(event) => {
              // Le sélecteur ne rend que `#rrggbb` : le canal alpha d'une valeur `#rrggbbaa` est gardé.
              const alpha = HEX_WITH_ALPHA.test(value) ? value.slice(7) : "";
              onCommit(event.target.value + alpha);
            }}
            className="h-(--cible) w-12 shrink-0 cursor-pointer rounded-(--rayon-controle) border border-(--contour) bg-transparent p-1"
          />
          <input
            id={id}
            type="text"
            value={draft ?? value}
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
            className="h-(--cible) w-40 rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-3 font-mono text-sm text-(--texte) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
          />
        </div>
        {error && (
          <p id={errorId} role="alert" className="mt-1 text-xs text-(--erreur)">
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
