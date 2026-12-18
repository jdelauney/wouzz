// Les champs du cadre de la bulle caméra, dans la rubrique « Bulle caméra » : l'arrondi des coins (de 0 à
// 100 %, grisé pour le rond) et le contour (épaisseur de 0 à 12 px, couleur).
// Présentation seule : les valeurs et les callbacks viennent de `CameraSection`.

import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  BubbleShape,
  PaletteEntry,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";

// Bornes du contour : celles du cœur (`BORDER_WIDTH_RANGE`), qui les revérifie.
const BORDER_RANGE = { min: 0, max: 12 };
// Bornes de l'arrondi : celles du cœur (`CORNER_PERCENT_RANGE`).
const CORNER_RANGE = { min: 0, max: 100 };

// Bornes de la taille : celles du cœur (`MIN_DIAMETER`, `MAX_DIAMETER`), qui les revérifie.
const SIZE_RANGE = { min: 120, max: 800 };

type SizeFieldProps = {
  /** Taille réelle de la bulle en px (celle que le cœur a rendue). */
  size: number;
  onChange: (size: number) => void;
};

/** La taille de la bulle : chaque cran s'applique aussitôt (la place est gardée par le cœur, pas de « garder » ici). */
export function SizeField({ size, onChange }: SizeFieldProps) {
  return (
    <ValueSlider
      label="Taille"
      value={size}
      {...SIZE_RANGE}
      step={10}
      unit="px"
      onChange={onChange}
      onCommit={() => undefined}
    />
  );
}

type CornerFieldProps = {
  shape: BubbleShape;
  cornerPercent: number;
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
};

/** L'arrondi des coins ; grisé quand la bulle est ronde (le disque n'a pas de coins). */
export function CornerField({
  shape,
  cornerPercent,
  onChange,
  onCommit,
}: CornerFieldProps) {
  return (
    <ValueSlider
      label="Arrondi"
      value={cornerPercent}
      {...CORNER_RANGE}
      unit="%"
      isDisabled={shape === "round"}
      onChange={(value) => onChange("camera_corner", value)}
      onCommit={onCommit}
    />
  );
}

type BorderFieldsProps = {
  borderWidth: number;
  borderColor: string;
  borderPalette: readonly PaletteEntry[];
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
};

/** Le contour : son épaisseur (« Aucun » à 0) et sa couleur ; chaque geste s'applique aussitôt, puis s'enregistre. */
export function BorderFields({
  borderWidth,
  borderColor,
  borderPalette,
  onChange,
  onCommit,
}: BorderFieldsProps) {
  return (
    <>
      <ValueSlider
        label="Contour"
        value={borderWidth}
        {...BORDER_RANGE}
        unit="px"
        format={(value) => (value === 0 ? "Aucun" : `${value} px`)}
        onChange={(value) => onChange("camera_border_width", value)}
        onCommit={onCommit}
      />
      <ColorSwatches
        label="Couleur du contour"
        palette={borderPalette}
        selectedId={borderColor}
        onSelect={(id) => {
          onChange("camera_border_color", id);
          onCommit();
        }}
      />
    </>
  );
}
