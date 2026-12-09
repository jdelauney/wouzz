// Les six formes de la rubrique « Annotations », en boutons à bascule, dans l'ordre des touches 1 à 6
// (le chiffre affiché est celui de la touche). Une seule forme est choisie, signalée par le contour et le fond.
// Présentation seule : la forme choisie et le callback viennent de la section.

import { RadioGroup } from "radix-ui";
import { type ReactNode, useId } from "react";
import type { AnnotationShape } from "@/shared/lib/settings-api";

type ShapeEntry = { id: AnnotationShape; label: string };

/** Les six formes, dans l'ordre des touches 1 à 6 : le chiffre affiché est celui de la touche. Exportées pour la rubrique « Raccourcis ». */
export const SHAPES: readonly ShapeEntry[] = [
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
export function ShapeChoices({ selectedId, onSelect }: ShapeChoicesProps) {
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
