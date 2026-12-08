// La rubrique « Annotations » : forme (six choix, la même que les touches 1 à 6 pendant le maintien),
// couleur du trait (pastilles), épaisseur (curseur avec sa valeur à droite), et « Rétablir » qui ramène
// le trait du préréglage actif. Les bornes sont celles du cœur (`tools_appearance.rs`), qui les revérifie.
// Le réglage vaut pour le prochain trait.
// Présentation seule : les valeurs et les callbacks viennent du container.

import {
  type Choice,
  ChoiceRadios,
} from "@/features/settings/ui/composites/choice-radios";
import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  AnnotationShape,
  AnnotationsAppearance,
  PaletteEntry,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const THICKNESS_RANGE = { min: 2, max: 12 };
/** Les six formes, dans l'ordre des touches 1 à 6. */
const SHAPES: readonly (Choice & { id: AnnotationShape })[] = [
  { id: "free", label: "Libre" },
  { id: "line", label: "Ligne" },
  { id: "arrow", label: "Flèche" },
  { id: "rectangle", label: "Rectangle" },
  { id: "rounded_rectangle", label: "Rectangle arrondi" },
  { id: "ellipse", label: "Ellipse" },
];
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

type AnnotationsSectionProps = {
  annotations: AnnotationsAppearance;
  palette: readonly PaletteEntry[];
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

export function AnnotationsSection({
  annotations,
  palette,
  onChange,
  onCommit,
  onReset,
}: AnnotationsSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <ChoiceRadios
        label="Forme"
        choices={SHAPES}
        selectedId={annotations.shape}
        onSelect={(id) => {
          onChange("annotations_shape", id);
          onCommit();
        }}
      />
      <ColorSwatches
        label="Couleur"
        palette={palette}
        selectedId={annotations.color}
        onSelect={(id) => {
          onChange("annotations_color", id);
          onCommit();
        }}
      />
      <ValueSlider
        label="Épaisseur"
        value={annotations.thickness}
        {...THICKNESS_RANGE}
        unit="px"
        onChange={(value) => onChange("annotations_thickness", value)}
        onCommit={onCommit}
      />
      <p className="text-xs text-(--texte-secondaire)">
        S'applique au prochain trait. Pendant le dessin, les touches 1 à 6
        changent la forme.
      </p>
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
