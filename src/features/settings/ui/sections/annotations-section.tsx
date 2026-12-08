// La rubrique « Annotations » : forme (six choix, la même que les touches 1 à 6 pendant le maintien),
// couleur du trait (pastilles), épaisseur (curseur avec sa valeur à droite), et « Rétablir » qui ramène
// le trait du préréglage actif. Les bornes sont celles du cœur (`tools_appearance.rs`), qui les revérifie.
// Le réglage vaut pour le prochain trait.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { RadioGroup } from "radix-ui";
import { type ReactNode, useId } from "react";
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
type ShapeEntry = { id: AnnotationShape; label: string };

/** Les six formes, dans l'ordre des touches 1 à 6 : le chiffre affiché est celui de la touche. */
const SHAPES: readonly ShapeEntry[] = [
  { id: "free", label: "Libre" },
  { id: "line", label: "Ligne" },
  { id: "arrow", label: "Flèche" },
  { id: "rectangle", label: "Rectangle" },
  { id: "rounded_rectangle", label: "Rectangle arrondi" },
  { id: "ellipse", label: "Cercle ou ellipse" },
];
/** Le signe de chaque forme, dessiné sur une grille de 16 × 16 (trait de l'icône, couleur du texte). */
const SIGNS: Record<AnnotationShape, ReactNode> = {
  free: <path d="M2 11 C4 3 6 13 8 8 S12 3 14 5" />,
  line: <path d="M3 13 L13 3" />,
  arrow: (
    <>
      <path d="M3 13 L12 4" />
      <path d="M6 3 H13 V10" />
    </>
  ),
  rectangle: <rect x="2.5" y="3.5" width="11" height="9" />,
  rounded_rectangle: <rect x="2.5" y="3.5" width="11" height="9" rx="3" />,
  ellipse: <ellipse cx="8" cy="8" rx="5.5" ry="4" />,
};
const SHAPE_CLASSES =
  "inline-flex h-(--cible) cursor-pointer items-center gap-2 rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-3 text-sm text-(--texte) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) data-[state=checked]:border-2 data-[state=checked]:border-(--texte) data-[state=checked]:bg-(--accent-doux)";
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

/** Le signe d'une forme : un SVG à taille fixe (sans `width`/`height`, il s'étalerait dans la WebView). */
function ShapeSign({ shape }: { shape: AnnotationShape }) {
  return (
    <svg
      aria-hidden="true"
      width="16"
      height="16"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      className="shrink-0"
    >
      {SIGNS[shape]}
    </svg>
  );
}

/** Une forme : signe, nom lu, et chiffre de la touche, lu comme description (hors du nom). */
function ShapeItem({ entry, touche }: { entry: ShapeEntry; touche: number }) {
  return (
    <RadioGroup.Item
      value={entry.id}
      aria-description={`touche ${touche}`}
      className={SHAPE_CLASSES}
    >
      <ShapeSign shape={entry.id} />
      <span>{entry.label}</span>
      <span
        aria-hidden="true"
        className="font-mono text-xs text-(--texte-secondaire)"
      >
        {touche}
      </span>
    </RadioGroup.Item>
  );
}

type ShapeChoicesProps = {
  selectedId: AnnotationShape;
  onSelect: (id: string) => void;
};

/** Les six formes en boutons à bascule, une seule choisie, signalée par le contour et le fond. */
function ShapeChoices({ selectedId, onSelect }: ShapeChoicesProps) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        Forme
      </span>
      <RadioGroup.Root
        aria-labelledby={labelId}
        value={selectedId}
        onValueChange={onSelect}
        orientation="horizontal"
        className="flex flex-wrap gap-2"
      >
        {SHAPES.map((shape, index) => (
          <ShapeItem key={shape.id} entry={shape} touche={index + 1} />
        ))}
      </RadioGroup.Root>
    </div>
  );
}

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
