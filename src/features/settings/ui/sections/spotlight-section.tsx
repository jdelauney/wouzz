// La rubrique « Projecteur » : rayon du cercle clair et assombrissement (curseurs avec leur valeur à
// droite), et « Rétablir » qui ramène le projecteur du préréglage « Tutoriel ». Les bornes sont celles
// du cœur (`tools_appearance.rs`), qui les revérifie.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  SettingId,
  SettingValue,
  SpotlightAppearance,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const RADIUS_RANGE = { min: 100, max: 400 };
const DARKNESS_RANGE = { min: 30, max: 90 };
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

type SpotlightSectionProps = {
  spotlight: SpotlightAppearance;
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

export function SpotlightSection({
  spotlight,
  onChange,
  onCommit,
  onReset,
}: SpotlightSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <ValueSlider
        label="Rayon"
        value={spotlight.radius}
        {...RADIUS_RANGE}
        step={10}
        unit="px"
        onChange={(value) => onChange("spotlight_radius", value)}
        onCommit={onCommit}
      />
      <ValueSlider
        label="Assombrissement"
        value={spotlight.darkness}
        {...DARKNESS_RANGE}
        unit="%"
        onChange={(value) => onChange("spotlight_darkness", value)}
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
