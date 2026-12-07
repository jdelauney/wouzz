// Une ligne de la liste des préréglages : son nom (affiché comme du texte, jamais interprété), puis
// « Choisir » ou « Actif », « Mettre à jour », « Renommer » et « Supprimer ». « Tutoriel » est écrit dans
// le code : aucun bouton pour le renommer ni le supprimer (le cœur le refuse aussi). Renommer ouvre un
// champ dans la ligne ; supprimer demande d'abord « Supprimer le préréglage <nom> ? » (bouton en couleur
// d'erreur). Le refus du cœur (nom pris, trop long, enregistrement impossible) s'affiche sous la ligne.

import { type FormEvent, useId, useState } from "react";
import { Button } from "@/shared/ui/button";

const ROW_BUTTON_CLASSES = "h-(--cible) shrink-0 cursor-pointer px-3 text-sm";
const TUTORIAL = "Tutoriel";
const INPUT_CLASSES =
  "h-(--cible) w-full min-w-0 rounded-(--rayon-controle) border bg-(--surface) px-3 text-sm text-(--texte)";
const ROW_CLASSES =
  "flex min-h-(--cible) flex-wrap items-center justify-between gap-3 rounded-(--rayon-controle) bg-(--surface) px-3 py-1 text-sm";

/** Le texte de la confirmation de suppression : il nomme le préréglage. */
export function deleteQuestion(name: string): string {
  return `Supprimer le préréglage ${name} ?`;
}

type Mode = "idle" | "renaming" | "confirming";

export type PresetRowProps = {
  name: string;
  isActive: boolean;
  /** Un réglage a changé depuis le choix du préréglage actif. */
  isModified: boolean;
  /** Une action est en cours : les boutons sont inactifs. */
  isBusy: boolean;
  onChoose: (name: string) => void;
  onUpdate: () => void;
  /** Rend le message du cœur si le nom est refusé, `null` si le renommage a réussi. */
  onRename: (name: string, newName: string) => Promise<string | null>;
  /** Rend le message du cœur si la suppression est refusée, `null` si elle a réussi. */
  onDelete: (name: string) => Promise<string | null>;
};

function RenameForm({
  name,
  isBusy,
  problem,
  onSubmit,
  onCancel,
}: {
  name: string;
  isBusy: boolean;
  problem: string | null;
  onSubmit: (newName: string) => void;
  onCancel: () => void;
}) {
  const inputId = useId();
  const [value, setValue] = useState(name);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit(value);
  };
  return (
    <form
      onSubmit={submit}
      className="flex w-full flex-wrap items-center gap-2"
    >
      <label htmlFor={inputId} className="sr-only">
        {`Nouveau nom du préréglage ${name}`}
      </label>
      <input
        id={inputId}
        type="text"
        value={value}
        autoComplete="off"
        // biome-ignore lint/a11y/noAutofocus: le champ vient d'être ouvert par « Renommer » : le curseur y va.
        autoFocus
        aria-invalid={problem !== null}
        onChange={(event) => setValue(event.target.value)}
        className={`${INPUT_CLASSES} flex-1 ${problem ? "border-(--erreur)" : "border-(--filet)"}`}
      />
      <Button
        type="submit"
        variant="outline"
        disabled={isBusy}
        className={ROW_BUTTON_CLASSES}
      >
        Renommer
      </Button>
      <Button
        type="button"
        variant="ghost"
        disabled={isBusy}
        onClick={onCancel}
        className={ROW_BUTTON_CLASSES}
      >
        Annuler
      </Button>
    </form>
  );
}

function DeleteConfirmation({
  name,
  isBusy,
  onConfirm,
  onCancel,
}: {
  name: string;
  isBusy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div className="flex w-full flex-wrap items-center justify-between gap-2">
      <p className="min-w-0 break-words">{deleteQuestion(name)}</p>
      <span className="flex shrink-0 items-center gap-2">
        <Button
          type="button"
          variant="destructive"
          disabled={isBusy}
          onClick={onConfirm}
          className={`${ROW_BUTTON_CLASSES} text-(--erreur)`}
        >
          Supprimer
        </Button>
        <Button
          type="button"
          variant="ghost"
          disabled={isBusy}
          onClick={onCancel}
          className={ROW_BUTTON_CLASSES}
        >
          Annuler
        </Button>
      </span>
    </div>
  );
}

export function PresetRow({
  name,
  isActive,
  isModified,
  isBusy,
  onChoose,
  onUpdate,
  onRename,
  onDelete,
}: PresetRowProps) {
  const [mode, setMode] = useState<Mode>("idle");
  const [problem, setProblem] = useState<string | null>(null);
  const isEditable = name !== TUTORIAL;

  const close = () => {
    setMode("idle");
    setProblem(null);
  };
  const open = (next: Mode) => {
    setProblem(null);
    setMode(next);
  };
  const rename = (newName: string) =>
    onRename(name, newName).then((refusal) =>
      refusal === null ? close() : setProblem(refusal),
    );
  const remove = () =>
    onDelete(name).then((refusal) => {
      if (refusal !== null) setProblem(refusal);
    });

  return (
    <li className="flex flex-col gap-1">
      <div className={ROW_CLASSES}>
        {mode === "renaming" && (
          <RenameForm
            name={name}
            isBusy={isBusy}
            problem={problem}
            onSubmit={rename}
            onCancel={close}
          />
        )}
        {mode === "confirming" && (
          <DeleteConfirmation
            name={name}
            isBusy={isBusy}
            onConfirm={remove}
            onCancel={close}
          />
        )}
        {mode === "idle" && (
          <>
            <span className="min-w-0 break-words">{name}</span>
            <span className="flex shrink-0 items-center gap-2">
              {isActive ? (
                <>
                  <span className="text-xs text-(--texte-secondaire)">
                    Actif{isModified && " (modifié)"}
                  </span>
                  {isModified && isEditable && (
                    <Button
                      type="button"
                      variant="outline"
                      disabled={isBusy}
                      onClick={onUpdate}
                      aria-label={`Mettre à jour le préréglage ${name}`}
                      className={ROW_BUTTON_CLASSES}
                    >
                      Mettre à jour
                    </Button>
                  )}
                </>
              ) : (
                <Button
                  type="button"
                  variant="ghost"
                  disabled={isBusy}
                  onClick={() => onChoose(name)}
                  aria-label={`Choisir le préréglage ${name}`}
                  className={ROW_BUTTON_CLASSES}
                >
                  Choisir
                </Button>
              )}
              {isEditable && (
                <>
                  <Button
                    type="button"
                    variant="ghost"
                    disabled={isBusy}
                    onClick={() => open("renaming")}
                    aria-label={`Renommer le préréglage ${name}`}
                    className={ROW_BUTTON_CLASSES}
                  >
                    Renommer
                  </Button>
                  <Button
                    type="button"
                    variant="ghost"
                    disabled={isBusy}
                    onClick={() => open("confirming")}
                    aria-label={`Supprimer le préréglage ${name}`}
                    className={ROW_BUTTON_CLASSES}
                  >
                    Supprimer
                  </Button>
                </>
              )}
            </span>
          </>
        )}
      </div>
      {problem && (
        <p role="alert" className="px-3 text-sm text-(--erreur)">
          {problem}
        </p>
      )}
    </li>
  );
}
