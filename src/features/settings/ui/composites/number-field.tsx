// Un champ numérique des Réglages : libellé, valeur tapée et unité. La saisie se valide à Entrée ou à la
// perte du focus, jamais à chaque chiffre (taper « 180 » ne passe pas par « 1 » puis « 18 » ramenés à une
// borne). Hors bornes ou pas un nombre : message, valeur précédente gardée. Échap annule la saisie en
// cours sans fermer la fenêtre. Présentation seule : la valeur et le callback viennent de la section.

import { useId, useState } from "react";

type NumberFieldProps = {
  label: string;
  value: number;
  min: number;
  max: number;
  /** Unité écrite à droite (« px », « % »). */
  unit?: string;
  /** Seuls les nombres entiers sont acceptés. */
  isInteger?: boolean;
  onCommit: (value: number) => void;
};

/** Le nombre tapé (virgule ou point), ou `null` si ce n'est pas un nombre fini. */
function parseNumber(text: string): number | null {
  const normalized = text.trim().replace(",", ".");
  if (normalized === "") return null;
  const parsed = Number(normalized);
  return Number.isFinite(parsed) ? parsed : null;
}

function display(value: number): string {
  return String(value).replace(".", ",");
}

function problemOf(
  parsed: number | null,
  { min, max, isInteger }: Pick<NumberFieldProps, "min" | "max" | "isInteger">,
): string | null {
  const range = `${display(min)} et ${display(max)}`;
  if (parsed === null || (isInteger && !Number.isInteger(parsed))) {
    return `Un nombre ${isInteger ? "entier " : ""}entre ${range}`;
  }
  return parsed < min || parsed > max ? `Entre ${range}` : null;
}

export function NumberField({
  label,
  value,
  min,
  max,
  unit,
  isInteger,
  onCommit,
}: NumberFieldProps) {
  const id = useId();
  const errorId = `${id}-error`;
  // Le texte en cours de saisie ; `null` : le champ montre la valeur gardée.
  const [draft, setDraft] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const commitDraft = () => {
    if (draft === null) return;
    const parsed = parseNumber(draft);
    const problem = problemOf(parsed, { min, max, isInteger });
    setDraft(null);
    setError(problem);
    if (problem === null && parsed !== null && parsed !== value) {
      onCommit(parsed);
    }
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") {
      event.preventDefault();
      commitDraft();
    } else if (event.key === "Escape" && draft !== null) {
      // Annule seulement la saisie : la fenêtre des Réglages reste ouverte.
      event.stopPropagation();
      setDraft(null);
      setError(null);
    }
  };

  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-start gap-4">
      <label htmlFor={id} className="pt-2.5 text-sm text-(--texte)">
        {label}
      </label>
      <div className="min-w-0">
        <div className="flex items-center gap-2">
          <input
            id={id}
            type="text"
            inputMode="decimal"
            value={draft ?? display(value)}
            aria-invalid={error !== null}
            aria-describedby={error ? errorId : undefined}
            onChange={(event) => {
              setDraft(event.target.value);
              setError(null);
            }}
            onFocus={(event) => event.target.select()}
            onKeyDown={onKeyDown}
            onBlur={commitDraft}
            className="h-(--cible) w-32 rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-3 font-mono text-sm text-(--texte) tabular-nums outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
          />
          {unit && (
            <span className="text-sm text-(--texte-secondaire)">{unit}</span>
          )}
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
