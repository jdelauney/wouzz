// La rubrique « Effets de clic » : couleur du clic gauche et du clic droit (pastilles), taille et durée
// de l'onde (curseurs avec leur valeur à droite), et « Rétablir » qui ramène les ondes du préréglage
// « Tutoriel ». Les bornes sont celles du cœur (`effects_appearance.rs`), qui les revérifie.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  ClicksAppearance,
  PaletteEntry,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const SIZE_RANGE = { min: 40, max: 160 };
const DURATION_RANGE = { min: 200, max: 800 };
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

type ClicksSectionProps = {
  clicks: ClicksAppearance;
  palette: readonly PaletteEntry[];
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

export function ClicksSection({
  clicks,
  palette,
  onChange,
  onCommit,
  onReset,
}: ClicksSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <ColorSwatches
        label="Clic gauche"
        palette={palette}
        selectedId={clicks.left_color}
        onSelect={(id) => {
          onChange("clicks_left_color", id);
          onCommit();
        }}
      />
      <ColorSwatches
        label="Clic droit"
        palette={palette}
        selectedId={clicks.right_color}
        onSelect={(id) => {
          onChange("clicks_right_color", id);
          onCommit();
        }}
      />
      <ValueSlider
        label="Taille"
        value={clicks.size}
        {...SIZE_RANGE}
        unit="px"
        onChange={(value) => onChange("clicks_size", value)}
        onCommit={onCommit}
      />
      <ValueSlider
        label="Durée"
        value={clicks.duration_ms}
        {...DURATION_RANGE}
        step={50}
        unit="ms"
        onChange={(value) => onChange("clicks_duration", value)}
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
