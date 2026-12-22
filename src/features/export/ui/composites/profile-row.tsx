// Une ligne de la liste des profils : le bouton d'option avec son nom (affiché comme du texte), son
// usage et ce qu'il change ; un profil personnel ajoute « Renommer » et « Supprimer », hors du libellé
// du bouton d'option. Renommer ouvre un champ à la place de la ligne ; supprimer demande d'abord
// « Supprimer le profil <nom> ? ». Le refus du cœur s'affiche sous la ligne.

import {
  type KeyboardEvent,
  type Ref,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import {
  type ExportProfile,
  MAX_SIZE_PROFILE_ID,
} from "@/shared/lib/export-api";
import { Button } from "@/shared/ui/button";
import {
  WeightLimitError,
  type WeightLimitField,
  WeightLimitInput,
} from "./weight-limit-input";

export type RowMode = "renaming" | "confirming";

/** La ligne en cours de renommage ou de confirmation : une seule à la fois. */
export interface RowEdit {
  id: string;
  mode: RowMode;
  /** Le refus du cœur, sinon `null`. */
  problem: string | null;
}

export interface RowEditing {
  edit: RowEdit | null;
  isBusy: boolean;
  start: (id: string, mode: RowMode) => void;
  cancel: () => void;
  rename: (profile: ExportProfile, name: string) => void;
  remove: (profile: ExportProfile) => void;
}

interface ProfileRowProps {
  profile: ExportProfile;
  isSelected: boolean;
  onSelect: (id: string) => void;
  editing: RowEditing;
  /** Le champ en Mo de « Taille maximale ». */
  maximumField: WeightLimitField;
}

const BUTTON_CLASSES = "h-(--cible) shrink-0 cursor-pointer px-3 text-sm";
const EDIT_CLASSES =
  "flex flex-wrap items-center justify-between gap-2 rounded-(--rayon-controle) border border-(--contour) px-3 py-1.5";

export function ProfileRow(props: ProfileRowProps) {
  const { profile, editing } = props;
  const edit = editing.edit?.id === profile.id ? editing.edit : null;
  const openers = useOpenerFocus(edit?.mode);
  const id = useId();
  // Le refus, relié à ce qui a le clavier pour un lecteur d'écran.
  const problemId = edit?.problem ? `${id}-problem` : undefined;
  const editRow = edit && { profile, edit, editing, problemId };
  return (
    <div className="shrink-0">
      {editRow && edit.mode === "renaming" && <RenameRow {...editRow} />}
      {editRow && edit.mode === "confirming" && <DeleteRow {...editRow} />}
      {edit === null && <ChoiceRow {...props} openers={openers} />}
      {profile.id === MAX_SIZE_PROFILE_ID && (
        <WeightLimitError field={props.maximumField} />
      )}
      {edit?.problem && (
        <p
          id={problemId}
          role="alert"
          className="px-3 pt-1 text-sm text-(--erreur)"
        >
          {edit.problem}
        </p>
      )}
    </div>
  );
}

// Annulé, le renommage ou la confirmation rend le clavier au bouton qui l'avait ouvert.
function useOpenerFocus(mode: RowMode | undefined) {
  const renaming = useRef<HTMLButtonElement>(null);
  const confirming = useRef<HTMLButtonElement>(null);
  const previous = useRef(mode);

  useEffect(() => {
    const closed = mode === undefined ? previous.current : undefined;
    previous.current = mode;
    // Seulement si le clavier était dans ce qui vient de disparaître.
    if (closed === undefined || document.activeElement !== document.body)
      return;
    const opener = closed === "renaming" ? renaming : confirming;
    opener.current?.focus();
  }, [mode]);

  return { renaming, confirming };
}

type Openers = Record<RowMode, Ref<HTMLButtonElement>>;

function ChoiceRow(props: ProfileRowProps & { openers: Openers }) {
  const { profile, editing, openers } = props;
  // Un nom de profil peut contenir des espaces : il ne sert pas d'identifiant dans la page.
  const id = useId();
  return (
    <div className="flex items-start rounded-(--rayon-controle) border border-transparent hover:bg-(--surface-relevee) has-checked:border-(--contour) has-checked:bg-(--accent-doux) has-[input:focus-visible]:outline-2 has-[input:focus-visible]:outline-(--focus)">
      <label className="flex min-w-0 flex-1 cursor-pointer items-start gap-3 px-3 py-1.5">
        <input
          type="radio"
          name="profile"
          value={profile.id}
          checked={props.isSelected}
          onChange={() => props.onSelect(profile.id)}
          aria-labelledby={id}
          aria-describedby={`${id}-detail`}
          className="mt-1 size-4 shrink-0 accent-(--accent) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
        />
        <span className="min-w-0">
          <span
            id={id}
            className="block text-base leading-tight font-semibold wrap-anywhere"
          >
            {profile.label}
          </span>
          <span id={`${id}-detail`} className="block text-sm leading-snug">
            {profile.usage}
            <span className="block text-(--texte-secondaire)">
              {profile.effect}
            </span>
          </span>
        </span>
      </label>
      {profile.id === MAX_SIZE_PROFILE_ID && <MaximumLimit {...props} />}
      {profile.isPersonal && (
        <span className="flex shrink-0 gap-1 self-center pr-1">
          <Button
            ref={openers.renaming}
            type="button"
            variant="ghost"
            disabled={editing.isBusy}
            onClick={() => editing.start(profile.id, "renaming")}
            aria-label={`Renommer le profil ${profile.label}`}
            className={BUTTON_CLASSES}
          >
            Renommer
          </Button>
          <Button
            ref={openers.confirming}
            type="button"
            variant="ghost"
            disabled={editing.isBusy}
            onClick={() => editing.start(profile.id, "confirming")}
            aria-label={`Supprimer le profil ${profile.label}`}
            className={BUTTON_CLASSES}
          >
            Supprimer
          </Button>
        </span>
      )}
    </div>
  );
}

// Hors du libellé du bouton d'option. Taper ou cliquer choisit « Taille maximale » ; un simple passage
// au clavier ne change pas le profil.
function MaximumLimit(props: ProfileRowProps) {
  const { profile, maximumField } = props;
  const select = () => {
    if (!props.isSelected) props.onSelect(profile.id);
  };
  return (
    <span className="self-center pr-3">
      <WeightLimitInput
        field={{
          ...maximumField,
          onChange: (text) => {
            select();
            maximumField.onChange(text);
          },
        }}
        label={`Limite de poids de « ${profile.label} », en Mo`}
        onClick={select}
      />
    </span>
  );
}

interface EditRowProps {
  profile: ExportProfile;
  edit: RowEdit;
  editing: RowEditing;
  /** Le message de refus affiché sous la ligne, s'il y en a un. */
  problemId: string | undefined;
}

// Pas de formulaire : la ligne est déjà dans celui de la fenêtre, qui exporte.
function RenameRow({ profile, edit, editing, problemId }: EditRowProps) {
  const id = useId();
  const inputRef = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(profile.label);
  const submit = () => {
    if (!editing.isBusy) editing.rename(profile, name);
  };
  const submitOnEnter = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    submit();
  };
  // Ouvert ou refusé : le clavier va au champ, sans toucher à ce qui est tapé.
  // biome-ignore lint/correctness/useExhaustiveDependencies: chaque refus redonne le focus
  useEffect(() => inputRef.current?.focus(), [edit.problem]);
  return (
    <div className={EDIT_CLASSES}>
      <label htmlFor={id} className="sr-only">
        {`Nouveau nom du profil ${profile.label}`}
      </label>
      <input
        id={id}
        ref={inputRef}
        type="text"
        value={name}
        autoComplete="off"
        spellCheck={false}
        aria-invalid={edit.problem !== null}
        aria-describedby={problemId}
        onChange={(event) => setName(event.target.value)}
        onKeyDown={submitOnEnter}
        className="h-(--cible) min-w-40 flex-1 rounded-(--rayon-controle) border border-(--contour) bg-(--surface) px-3 text-sm text-(--texte) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) aria-invalid:border-(--erreur)"
      />
      <Button
        type="button"
        variant="outline"
        disabled={editing.isBusy}
        onClick={submit}
        className={BUTTON_CLASSES}
      >
        Renommer
      </Button>
      <Button
        type="button"
        variant="ghost"
        onClick={editing.cancel}
        aria-label="Annuler le renommage"
        className={BUTTON_CLASSES}
      >
        Annuler
      </Button>
    </div>
  );
}

function DeleteRow({ profile, edit, editing, problemId }: EditRowProps) {
  const questionId = useId();
  // La question, puis le refus : lus avec le bouton qui a le clavier.
  const description = [questionId, problemId].filter(Boolean).join(" ");
  const cancelRef = useRef<HTMLButtonElement>(null);
  // Le clavier part d'« Annuler » : Entrée ne supprime jamais par mégarde.
  // biome-ignore lint/correctness/useExhaustiveDependencies: chaque refus redonne le focus
  useEffect(() => cancelRef.current?.focus(), [edit.problem]);
  return (
    <div className={EDIT_CLASSES}>
      <p id={questionId} className="min-w-0 flex-1 text-sm wrap-anywhere">
        {`Supprimer le profil ${profile.label} ?`}
      </p>
      <span className="flex shrink-0 items-center gap-2">
        <Button
          type="button"
          variant="destructive"
          disabled={editing.isBusy}
          onClick={() => editing.remove(profile)}
          aria-describedby={description}
          className={`${BUTTON_CLASSES} text-(--erreur)`}
        >
          Supprimer
        </Button>
        <Button
          ref={cancelRef}
          type="button"
          variant="ghost"
          onClick={editing.cancel}
          aria-label="Annuler la suppression"
          aria-describedby={description}
          className={BUTTON_CLASSES}
        >
          Annuler
        </Button>
      </span>
    </div>
  );
}
