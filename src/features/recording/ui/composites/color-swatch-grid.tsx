import type { AnnotationColor } from "@/shared/lib/recording-api";
import { cn } from "@/shared/lib/utils";
import { useSwatchNavigation } from "./use-swatch-navigation";

interface ColorSwatchGridProps {
  palette: AnnotationColor[];
  currentId: string;
  onChoose: (colorId: string) => void;
  onClose: () => void;
}

// La grille compacte de 6 × 2 pastilles de 20 px. Elle se place par rapport à la pilule (premier
// ancêtre positionné), pas à la pastille, pour ne jamais dépasser de la fenêtre de la barre.
export function ColorSwatchGrid({
  palette,
  currentId,
  onChoose,
  onClose,
}: ColorSwatchGridProps) {
  const currentIndex = palette.findIndex((color) => color.id === currentId);
  const { setSwatchRef, handleKeyDown } = useSwatchNavigation(
    palette.length,
    currentIndex,
    onClose,
  );

  return (
    <div
      role="radiogroup"
      aria-label="Couleur des annotations"
      className="absolute top-[calc(100%+6px)] left-1/2 z-10 grid -translate-x-1/2 grid-cols-6 gap-1 rounded-(--rayon-controle) bg-(--surface-relevee) p-1.5 [box-shadow:var(--ombre-flottante)]"
    >
      {palette.map((color, index) => {
        const isCurrent = color.id === currentId;
        return (
          // biome-ignore lint/a11y/useSemanticElements: pastille de couleur en grille, sans équivalent natif
          <button
            key={color.id}
            ref={setSwatchRef(index)}
            type="button"
            role="radio"
            aria-checked={isCurrent}
            aria-label={color.label}
            title={color.label}
            tabIndex={isCurrent ? 0 : -1}
            onClick={() => onChoose(color.id)}
            onKeyDown={(event) => handleKeyDown(event, index)}
            className={cn(
              "grid size-5 cursor-pointer place-items-center rounded-full border border-(--texte-secondaire) p-0 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-(--focus)",
              isCurrent && "outline-2 outline-offset-1 outline-(--texte)",
            )}
            style={{ backgroundColor: color.hex }}
          >
            {isCurrent && <CheckGlyph />}
          </button>
        );
      })}
    </div>
  );
}

// Coche à double trait (sombre dessous, claire dessus) : lisible sur toutes les couleurs, du blanc au noir.
function CheckGlyph() {
  return (
    <svg
      viewBox="0 0 24 24"
      width="12"
      height="12"
      fill="none"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="m5 12.5 4.5 4.5L19 7.5" stroke="#000" strokeWidth="5" />
      <path d="m5 12.5 4.5 4.5L19 7.5" stroke="#fff" strokeWidth="2.5" />
    </svg>
  );
}
