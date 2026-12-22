// Les réglages du profil, sous la liste : définition, qualité de l'image ou limite de poids, qualité du
// son, puis le nom sous lequel les enregistrer. Présentation seule : les valeurs et les gestes viennent de l'écran.

import { type KeyboardEvent, useEffect, useId, useRef } from "react";
import type { ProfileSettings as Settings } from "@/shared/lib/export-api";
import { Button } from "@/shared/ui/button";
import { Slider } from "@/shared/ui/slider";
import {
  WeightLimitError,
  type WeightLimitField,
  WeightLimitInput,
} from "./weight-limit-input";

const DEFINITIONS: { id: Settings["definition"]; label: string }[] = [
  { id: "original", label: "D'origine" },
  { id: "1080p", label: "1080p" },
  { id: "720p", label: "720p" },
];
const SOUNDS: { id: Settings["sound"]; label: string }[] = [
  { id: "light", label: "Légère" },
  { id: "normal", label: "Normale" },
  { id: "high", label: "Élevée" },
];
/** La jauge du cœur va de 0 (« plus léger ») à 7 (« plus net »). */
const MAX_QUALITY = 7;

interface ProfileSettingsProps {
  settings: Settings;
  onChange: (settings: Settings) => void;
  name: string;
  onNameChange: (name: string) => void;
  /** Le refus du cœur, affiché sous le champ du nom. */
  nameError: string | null;
  isSaving: boolean;
  onSave: () => void;
  /**
   * La limite de poids qui remplace la qualité de l'image : son champ, ou « in-list » quand il est
   * déjà sur la ligne du profil. Absente : la jauge.
   */
  weightLimit?: WeightLimitField | "in-list";
  /** « Mettre à jour » : absent sans profil personnel modifié. */
  update?: ProfileUpdate;
}

interface ProfileUpdate {
  profileName: string;
  /** Le refus du cœur, sinon `null`. */
  error: string | null;
  isBusy: boolean;
  onUpdate: () => void;
}

export function ProfileSettings(props: ProfileSettingsProps) {
  const { settings, onChange } = props;
  return (
    <div className="flex flex-col gap-1 border-t border-(--filet) pt-2">
      <Choices
        legend="Définition"
        name="definition"
        choices={DEFINITIONS}
        selected={settings.definition}
        onSelect={(definition) => onChange({ ...settings, definition })}
        hint="L'image n'est jamais agrandie."
      />
      {props.weightLimit === undefined ? (
        <QualityGauge
          value={settings.quality}
          onChange={(quality) => onChange({ ...settings, quality })}
        />
      ) : (
        <WeightLimitRow field={props.weightLimit} />
      )}
      <Choices
        legend="Qualité du son"
        name="sound"
        choices={SOUNDS}
        selected={settings.sound}
        onSelect={(sound) => onChange({ ...settings, sound })}
      />
      {props.update && <UpdateRow {...props.update} />}
      <NameField {...props} />
    </div>
  );
}

function WeightLimitRow({ field }: { field: WeightLimitField | "in-list" }) {
  return (
    <div>
      <div className="flex min-h-(--cible) items-center gap-3 text-sm">
        <span className="w-32 shrink-0 font-semibold">Limite de poids</span>
        {field === "in-list" ? (
          <span className="text-(--texte-secondaire)">
            À saisir à côté de « Taille maximale », dans la liste.
          </span>
        ) : (
          <WeightLimitInput field={field} label="Limite de poids, en Mo" />
        )}
      </div>
      {field !== "in-list" && <WeightLimitError field={field} />}
    </div>
  );
}

function UpdateRow({ profileName, error, isBusy, onUpdate }: ProfileUpdate) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button
        type="button"
        variant="outline"
        disabled={isBusy}
        onClick={onUpdate}
        aria-label={`Mettre à jour le profil ${profileName}`}
        className="h-(--cible) cursor-pointer px-4 text-sm"
      >
        Mettre à jour
      </Button>
      {error !== null && (
        <p role="alert" className="text-sm font-medium text-(--erreur)">
          {error}
        </p>
      )}
    </div>
  );
}

interface ChoicesProps<Id extends string> {
  legend: string;
  name: string;
  choices: { id: Id; label: string }[];
  selected: Id;
  onSelect: (id: Id) => void;
  hint?: string;
}

function Choices<Id extends string>(props: ChoicesProps<Id>) {
  return (
    <fieldset>
      <legend className="float-left mr-3 flex min-h-(--cible) w-32 items-center text-sm font-semibold">
        {props.legend}
      </legend>
      <div className="flex flex-wrap items-center gap-x-5">
        {props.choices.map((choice) => (
          <label
            key={choice.id}
            className="flex min-h-(--cible) cursor-pointer items-center gap-2 text-sm"
          >
            <input
              type="radio"
              name={props.name}
              value={choice.id}
              checked={choice.id === props.selected}
              onChange={() => props.onSelect(choice.id)}
              className="size-4 accent-(--accent) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
            />
            {choice.label}
          </label>
        ))}
        {props.hint && (
          <span className="text-sm text-(--texte-secondaire)">
            {props.hint}
          </span>
        )}
      </div>
    </fieldset>
  );
}

interface QualityGaugeProps {
  value: number;
  onChange: (value: number) => void;
}

function QualityGauge({ value, onChange }: QualityGaugeProps) {
  const valueText = `${value + 1} sur ${MAX_QUALITY + 1}`;
  return (
    <div className="flex items-center gap-3 text-sm">
      <span className="w-32 shrink-0 font-semibold" aria-hidden="true">
        Qualité de l'image
      </span>
      <span className="shrink-0 text-(--texte-secondaire)">Plus léger</span>
      <Slider
        label="Qualité de l'image, de plus léger à plus net"
        valueText={valueText}
        min={0}
        max={MAX_QUALITY}
        step={1}
        value={[value]}
        onValueChange={([next]) => onChange(next)}
      />
      <span className="shrink-0 text-(--texte-secondaire)">Plus net</span>
      <output className="w-14 shrink-0 text-right font-mono tabular-nums">
        {value + 1}/{MAX_QUALITY + 1}
      </output>
    </div>
  );
}

function NameField(props: ProfileSettingsProps) {
  const { name, nameError, isSaving, onSave } = props;
  const id = useId();
  const inputRef = useRef<HTMLInputElement>(null);
  // Un refus ramène au champ à corriger, sans toucher à ce qui est tapé.
  useEffect(() => {
    if (nameError !== null) inputRef.current?.focus();
  }, [nameError]);
  // Entrée enregistre le profil : sans cela, elle enverrait le formulaire, donc exporterait.
  const saveOnEnter = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    if (!isSaving) onSave();
  };
  return (
    <div>
      <div className="flex flex-wrap items-center gap-3">
        <label htmlFor={id} className="w-32 text-sm font-semibold">
          Nom du profil
        </label>
        <input
          id={id}
          ref={inputRef}
          type="text"
          value={name}
          autoComplete="off"
          spellCheck={false}
          aria-invalid={nameError !== null}
          aria-describedby={nameError === null ? undefined : `${id}-error`}
          onChange={(event) => props.onNameChange(event.target.value)}
          onKeyDown={saveOnEnter}
          className="h-(--cible) min-w-40 flex-1 rounded-(--rayon-controle) border border-(--contour) bg-(--surface) px-3 text-sm text-(--texte) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) aria-invalid:border-(--erreur)"
        />
        <Button
          type="button"
          variant="outline"
          disabled={isSaving}
          onClick={onSave}
          className="h-(--cible) cursor-pointer px-4 text-sm"
        >
          Enregistrer ce profil
        </Button>
      </div>
      {nameError !== null && (
        <p
          id={`${id}-error`}
          role="alert"
          className="mt-1 text-sm font-medium text-(--erreur)"
        >
          {nameError}
        </p>
      )}
    </div>
  );
}
