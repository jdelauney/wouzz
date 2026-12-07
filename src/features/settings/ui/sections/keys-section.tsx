// La rubrique « Affichage des touches » : position du bandeau (quatre places), taille du texte et durée
// d'affichage (curseurs avec leur valeur à droite), et « Rétablir » qui ramène le bandeau du préréglage
// « Tutoriel ». Les bornes sont celles du cœur (`effects_appearance.rs`), qui les revérifie.
// Présentation seule : les valeurs et les callbacks viennent du container.

import {
  type Choice,
  ChoiceRadios,
} from "@/features/settings/ui/composites/choice-radios";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  KeysAppearance,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const TEXT_SIZE_RANGE = { min: 16, max: 48 };
const DURATION_RANGE = { min: 1000, max: 4000 };
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Les quatre places du cœur (`KeysPosition`), dans l'ordre où la page les montre.
const POSITIONS: readonly Choice[] = [
  { id: "bottom_center", label: "Bas centre" },
  { id: "bottom_left", label: "Bas gauche" },
  { id: "bottom_right", label: "Bas droite" },
  { id: "top_center", label: "Haut centre" },
];

/** « 2 s », « 2,5 s » : la durée est réglée en millisecondes, lue en secondes. */
function formatSeconds(milliseconds: number): string {
  return `${(milliseconds / 1000).toLocaleString("fr-FR")} s`;
}

type KeysSectionProps = {
  keys: KeysAppearance;
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

export function KeysSection({
  keys,
  onChange,
  onCommit,
  onReset,
}: KeysSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <ChoiceRadios
        label="Position"
        choices={POSITIONS}
        selectedId={keys.position}
        onSelect={(id) => {
          onChange("keys_position", id);
          onCommit();
        }}
      />
      <ValueSlider
        label="Taille du texte"
        value={keys.text_size}
        {...TEXT_SIZE_RANGE}
        unit="px"
        onChange={(value) => onChange("keys_text_size", value)}
        onCommit={onCommit}
      />
      <ValueSlider
        label="Durée"
        value={keys.duration_ms}
        {...DURATION_RANGE}
        step={100}
        unit="s"
        format={formatSeconds}
        onChange={(value) => onChange("keys_duration", value)}
        onCommit={onCommit}
      />
      <div className="mt-4">
        <Button
          type="button"
          variant="outline"
          onClick={onReset}
          className={BUTTON_CLASSES}
        >
          Rétablir
        </Button>
      </div>
    </div>
  );
}
