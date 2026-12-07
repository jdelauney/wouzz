// La rubrique « Préréglages » : la liste (« Tutoriel » d'abord, le préréglage actif marqué, suivi de « (modifié) » si
// un réglage a changé depuis), un bouton « Choisir » sur les autres, « Mettre à jour » sur l'actif modifié (jamais sur
// « Tutoriel », écrit dans le code), puis le champ
// « Nom » et « Enregistrer mes réglages » directement sous la liste. Le nom est affiché comme du texte, jamais
// interprété. Un refus du cœur (nom vide, pris, trop long, 20 déjà) s'affiche à côté du champ, qui garde la saisie.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { type FormEvent, useId } from "react";
import { Button } from "@/shared/ui/button";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";
const ROW_BUTTON_CLASSES = "h-(--cible) shrink-0 cursor-pointer px-3 text-sm";

/** « Tutoriel » est écrit dans le code : il ne se met pas à jour. */
const TUTORIAL = "Tutoriel";
const INPUT_CLASSES =
  "h-(--cible) w-full min-w-0 rounded-(--rayon-controle) border bg-(--surface) px-3 text-sm text-(--texte) placeholder:text-(--texte-secondaire)";

type PresetsSectionProps = {
  /** « Tutoriel » d'abord, puis les préréglages du créateur dans l'ordre de création. */
  names: readonly string[];
  active: string;
  /** Un réglage a changé depuis le choix du préréglage actif. */
  isModified: boolean;
  max: number;
  name: string;
  /** Le message du cœur pour la dernière tentative ; `null` : rien à dire. */
  problem: string | null;
  isSaving: boolean;
  onNameChange: (name: string) => void;
  onSave: () => void;
  onChoose: (name: string) => void;
  onUpdate: () => void;
};

function PresetList({
  names,
  active,
  isModified,
  isSaving,
  onChoose,
  onUpdate,
}: Pick<
  PresetsSectionProps,
  "names" | "active" | "isModified" | "isSaving" | "onChoose" | "onUpdate"
>) {
  return (
    <ul aria-label="Préréglages" className="flex flex-col gap-1">
      {names.map((name) => (
        <li
          key={name}
          className="flex min-h-(--cible) items-center justify-between gap-3 rounded-(--rayon-controle) bg-(--surface) px-3 text-sm"
        >
          <span className="min-w-0 break-words">{name}</span>
          {name === active ? (
            <span className="flex shrink-0 items-center gap-3">
              <span className="text-xs text-(--texte-secondaire)">
                Actif{isModified && " (modifié)"}
              </span>
              {isModified && name !== TUTORIAL && (
                <Button
                  type="button"
                  variant="outline"
                  disabled={isSaving}
                  onClick={onUpdate}
                  aria-label={`Mettre à jour le préréglage ${name}`}
                  className={ROW_BUTTON_CLASSES}
                >
                  Mettre à jour
                </Button>
              )}
            </span>
          ) : (
            <Button
              type="button"
              variant="ghost"
              disabled={isSaving}
              onClick={() => onChoose(name)}
              aria-label={`Choisir le préréglage ${name}`}
              className={ROW_BUTTON_CLASSES}
            >
              Choisir
            </Button>
          )}
        </li>
      ))}
    </ul>
  );
}

export function PresetsSection({
  names,
  active,
  isModified,
  max,
  name,
  problem,
  isSaving,
  onNameChange,
  onSave,
  onChoose,
  onUpdate,
}: PresetsSectionProps) {
  const inputId = useId();
  const problemId = useId();

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSave();
  };

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-col gap-2">
        <PresetList
          names={names}
          active={active}
          isModified={isModified}
          isSaving={isSaving}
          onChoose={onChoose}
          onUpdate={onUpdate}
        />
        <p className="text-xs text-(--texte-secondaire)">
          {names.length} sur {max} préréglages.
          {names.length === 1 &&
            " Enregistrez vos réglages sous un nom pour en créer un autre."}
        </p>
      </div>
      <form onSubmit={submit} className="flex flex-col gap-2">
        <label htmlFor={inputId} className="text-sm text-(--texte)">
          Nom
        </label>
        <input
          id={inputId}
          type="text"
          value={name}
          autoComplete="off"
          aria-invalid={problem !== null}
          aria-describedby={problem ? problemId : undefined}
          onChange={(event) => onNameChange(event.target.value)}
          className={`${INPUT_CLASSES} ${problem ? "border-(--erreur)" : "border-(--filet)"}`}
        />
        {problem && (
          <p id={problemId} role="alert" className="text-sm text-(--erreur)">
            {problem}
          </p>
        )}
        <div className="mt-2">
          <Button
            type="submit"
            variant="outline"
            disabled={isSaving}
            className={BUTTON_CLASSES}
          >
            Enregistrer mes réglages
          </Button>
        </div>
      </form>
    </div>
  );
}
