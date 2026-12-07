// La rubrique « Préréglages » : la liste (« Tutoriel » d'abord, le préréglage actif marqué, suivi de « (modifié) » si
// un réglage a changé depuis), un bouton « Choisir » sur les autres, « Mettre à jour » sur l'actif modifié, « Renommer » et « Supprimer » sur
// ceux du créateur (jamais sur « Tutoriel », écrit dans le code : voir `PresetRow`), puis le champ
// « Nom » et « Enregistrer mes réglages » directement sous la liste. Le nom est affiché comme du texte, jamais
// interprété. Un refus de création (nom vide, pris, trop long, 20 déjà) s'affiche sous le champ, qui garde la saisie ;
// un refus de « Choisir » ou « Mettre à jour » s'affiche sous la liste.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { type FormEvent, useId } from "react";
import { PresetRow } from "@/features/settings/ui/composites/preset-row";
import { Button } from "@/shared/ui/button";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";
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
  /** Le refus du cœur pour la création du préréglage ; `null` : rien à dire. */
  problem: string | null;
  /** Le refus du cœur pour « Choisir » ou « Mettre à jour » ; `null` : rien à dire. */
  listProblem: string | null;
  isSaving: boolean;
  onNameChange: (name: string) => void;
  onSave: () => void;
  onChoose: (name: string) => void;
  onUpdate: () => void;
  /** Rend le message du cœur si le nom est refusé, `null` si le renommage a réussi. */
  onRename: (name: string, newName: string) => Promise<string | null>;
  /** Rend le message du cœur si la suppression est refusée, `null` si elle a réussi. */
  onDelete: (name: string) => Promise<string | null>;
};

function PresetList({
  names,
  active,
  isModified,
  isSaving,
  onChoose,
  onUpdate,
  onRename,
  onDelete,
}: Pick<
  PresetsSectionProps,
  | "names"
  | "active"
  | "isModified"
  | "isSaving"
  | "onChoose"
  | "onUpdate"
  | "onRename"
  | "onDelete"
>) {
  return (
    <ul aria-label="Préréglages" className="flex flex-col gap-1">
      {names.map((name) => (
        <PresetRow
          key={name}
          name={name}
          isActive={name === active}
          isModified={isModified}
          isBusy={isSaving}
          onChoose={onChoose}
          onUpdate={onUpdate}
          onRename={onRename}
          onDelete={onDelete}
        />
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
  listProblem,
  isSaving,
  onNameChange,
  onSave,
  onChoose,
  onUpdate,
  onRename,
  onDelete,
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
          onRename={onRename}
          onDelete={onDelete}
        />
        {listProblem && (
          <p role="alert" className="text-sm text-(--erreur)">
            {listProblem}
          </p>
        )}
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
