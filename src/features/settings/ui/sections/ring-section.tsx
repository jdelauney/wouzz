// La rubrique « Anneau » : couleur (pastilles), taille, épaisseur et opacité (curseurs avec leur
// valeur à droite), et « Rétablir » qui ramène l'anneau du préréglage « Tutoriel ». Les bornes sont
// celles du cœur (`appearance.rs`), qui les revérifie : la page ne propose que des valeurs permises.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  PaletteEntry,
  RingAppearance,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const SIZE_RANGE = { min: 24, max: 96 };
const THICKNESS_RANGE = { min: 2, max: 10 };
const OPACITY_RANGE = { min: 30, max: 100 };
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

type RingSectionProps = {
  ring: RingAppearance;
  palette: readonly PaletteEntry[];
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

export function RingSection({
  ring,
  palette,
  onChange,
  onCommit,
  onReset,
}: RingSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <ColorSwatches
        label="Couleur"
        palette={palette}
        selectedId={ring.color}
        onSelect={(id) => {
          onChange("ring_color", id);
          onCommit();
        }}
      />
      <ValueSlider
        label="Taille"
        value={ring.size}
        {...SIZE_RANGE}
        unit="px"
        onChange={(value) => onChange("ring_size", value)}
        onCommit={onCommit}
      />
      <ValueSlider
        label="Épaisseur"
        value={ring.thickness}
        {...THICKNESS_RANGE}
        unit="px"
        onChange={(value) => onChange("ring_thickness", value)}
        onCommit={onCommit}
      />
      <ValueSlider
        label="Opacité"
        value={ring.opacity}
        {...OPACITY_RANGE}
        unit="%"
        onChange={(value) => onChange("ring_opacity", value)}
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
