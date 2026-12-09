// La rubrique « Annotations » : forme (six choix, la même que les touches 1 à 6 pendant le maintien),
// couleur du trait (pastilles), épaisseur (curseur avec sa valeur à droite), « Effacer après » (Jamais, ou
// 2 à 10 s) et « Rétablir » qui ramène le trait du préréglage actif. Les bornes sont celles du cœur
// (`tools_appearance.rs`), qui les revérifie. Forme, couleur et épaisseur valent pour le prochain trait.
// Présentation seule : les valeurs et les callbacks viennent du container.

import {
  type Choice,
  ChoiceRadios,
} from "@/features/settings/ui/composites/choice-radios";
import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ShapeChoices } from "@/features/settings/ui/composites/shape-choices";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  AnnotationsAppearance,
  PaletteEntry,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const THICKNESS_RANGE = { min: 2, max: 12 };
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";
const NEVER_ID = "0";

// « Jamais » (0), puis 2 à 10 secondes (bornes du cœur : `ANNOTATION_CLEAR_AFTER_RANGE`).
const CLEAR_AFTER_CHOICES: readonly Choice[] = [
  { id: NEVER_ID, label: "Jamais" },
  ...Array.from({ length: 9 }, (_, index) => ({
    id: String(index + 2),
    label: `${index + 2} s`,
  })),
];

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
      <ShapeChoices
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
      <ChoiceRadios
        label="Effacer après"
        choices={CLEAR_AFTER_CHOICES}
        selectedId={String(annotations.clear_after_secs)}
        onSelect={(id) => {
          onChange("annotations_clear_after", Number(id));
          onCommit();
        }}
      />
      <p className="text-xs text-(--texte-secondaire)">
        La forme, la couleur et l'épaisseur s'appliquent au prochain trait.
        Pendant le dessin, les touches 1 à 6 changent la forme. Échap efface
        tout.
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
