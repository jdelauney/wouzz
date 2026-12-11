// Un champ numérique combiné : une liste déroulante de valeurs usuelles ET une valeur tapée au clavier,
// avec son unité visible (« px »). Toute la liste s'affiche à l'ouverture, quel que soit le nombre déjà
// saisi (aucun filtrage : c'est pourquoi le `datalist` natif n'est pas employé). La saisie se valide à
// Entrée ou à la perte du focus, jamais à chaque chiffre ; hors bornes, la valeur précédente est gardée
// et un message le dit. Accessible : `role="combobox"`, flèches, Entrée, Échap. Échap dans la liste
// ouverte ne ferme que la liste : l'événement n'atteint pas la fenêtre qui l'écoute.
// Présentation seule : la valeur et le callback viennent de l'appelant.

import { cn } from "cn";
import { ChevronDown } from "lucide-react";
import { useId, useState } from "react";

type NumberComboboxProps = {
  /** Nom accessible du champ (le libellé visible l'affiche déjà). */
  label: string;
  value: number;
  /** Les valeurs proposées dans la liste, dans l'ordre d'affichage. */
  options: readonly number[];
  min: number;
  max: number;
  unit: string;
  /** Une valeur choisie dans la liste ou saisie et validée, toujours dans les bornes. */
  onCommit: (value: number) => void;
};

const NO_ACTIVE_OPTION = -1;
const INTEGER_PATTERN = /^\d{1,6}$/;

/** Le nombre entier saisi, ou `null` si ce n'est pas un entier dans les bornes. */
function parseWithin(text: string, min: number, max: number): number | null {
  const trimmed = text.trim();
  if (!INTEGER_PATTERN.test(trimmed)) return null;
  const parsed = Number(trimmed);
  return parsed >= min && parsed <= max ? parsed : null;
}

type Pointer = { active: number; isOpen: boolean };

export function NumberCombobox({
  label,
  value,
  options,
  min,
  max,
  unit,
  onCommit,
}: NumberComboboxProps) {
  const id = useId();
  const listId = `${id}-list`;
  const errorId = `${id}-error`;
  // Le texte en cours de saisie ; `null` : le champ montre la valeur gardée.
  const [draft, setDraft] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [pointer, setPointer] = useState<Pointer>({
    active: NO_ACTIVE_OPTION,
    isOpen: false,
  });
  const optionId = (index: number) => `${id}-option-${index}`;

  const close = () => setPointer({ active: NO_ACTIVE_OPTION, isOpen: false });

  const open = () =>
    setPointer({ active: options.indexOf(value), isOpen: true });

  const commitValue = (next: number) => {
    setDraft(null);
    setError(null);
    close();
    if (next !== value) onCommit(next);
  };

  const commitDraft = () => {
    if (draft === null) return;
    const parsed = parseWithin(draft, min, max);
    if (parsed === null) {
      setDraft(null);
      setError(`Entre ${min} et ${max} ${unit}`);
      return;
    }
    commitValue(parsed);
  };

  const moveActive = (step: number) => {
    if (!pointer.isOpen) return open();
    const last = options.length - 1;
    const from = pointer.active;
    const next =
      from === NO_ACTIVE_OPTION
        ? step > 0
          ? 0
          : last
        : Math.min(last, Math.max(0, from + step));
    setPointer({ active: next, isOpen: true });
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      moveActive(event.key === "ArrowDown" ? 1 : -1);
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (pointer.isOpen && pointer.active !== NO_ACTIVE_OPTION) {
        commitValue(options[pointer.active]);
      } else {
        commitDraft();
        close();
      }
    } else if (event.key === "Escape" && pointer.isOpen) {
      // Seule la liste se ferme : la fenêtre des Réglages reste ouverte.
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  };

  const onBlur = () => {
    commitDraft();
    close();
  };

  const activeId =
    pointer.isOpen && pointer.active !== NO_ACTIVE_OPTION
      ? optionId(pointer.active)
      : undefined;

  return (
    <div className="relative min-w-0">
      <div className="flex items-center gap-2">
        <div className="relative w-32">
          <input
            role="combobox"
            type="text"
            inputMode="numeric"
            aria-label={label}
            aria-expanded={pointer.isOpen}
            aria-controls={listId}
            aria-activedescendant={activeId}
            aria-autocomplete="none"
            aria-invalid={error !== null}
            aria-describedby={error ? errorId : undefined}
            value={draft ?? String(value)}
            onChange={(event) => {
              setDraft(event.target.value);
              setError(null);
              // Ce qui est tapé prime : Entrée ne doit pas reprendre l'option qui était active.
              setPointer((current) => ({
                ...current,
                active: NO_ACTIVE_OPTION,
              }));
            }}
            onFocus={(event) => event.target.select()}
            onClick={() => (pointer.isOpen ? close() : open())}
            onKeyDown={onKeyDown}
            onBlur={onBlur}
            className="h-(--cible) w-full rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) pr-9 pl-3 font-mono text-sm text-(--texte) tabular-nums outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
          />
          <ChevronDown
            className="pointer-events-none absolute top-1/2 right-3 size-4 -translate-y-1/2 text-(--texte-secondaire)"
            aria-hidden="true"
          />
          {pointer.isOpen && (
            <div
              id={listId}
              role="listbox"
              aria-label={label}
              className="absolute top-full z-50 mt-1 max-h-60 w-full overflow-y-auto rounded-(--rayon-controle) border border-(--filet) bg-(--surface-relevee) p-1 [box-shadow:var(--ombre-flottante)]"
            >
              {options.map((option, index) => (
                // biome-ignore lint/a11y/useKeyWithClickEvents: le clavier passe par le champ (flèches, Entrée)
                <div
                  key={option}
                  id={optionId(index)}
                  role="option"
                  // Le focus reste dans le champ (`aria-activedescendant`) : l'option n'est pas dans l'ordre de Tab.
                  tabIndex={-1}
                  aria-selected={option === value}
                  // Le clic ne retire pas le focus du champ : sinon la perte du focus validerait la saisie avant le choix.
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => commitValue(option)}
                  className={cn(
                    "flex min-h-(--cible) cursor-pointer items-center rounded-(--rayon-controle) px-3 font-mono text-sm tabular-nums",
                    index === pointer.active && "bg-(--accent-doux)",
                    option === value && "font-semibold",
                  )}
                >
                  {option}
                </div>
              ))}
            </div>
          )}
        </div>
        <span className="text-sm text-(--texte-secondaire)">{unit}</span>
      </div>
      {error && (
        <p id={errorId} role="alert" className="mt-1 text-xs text-(--erreur)">
          {error}
        </p>
      )}
    </div>
  );
}
