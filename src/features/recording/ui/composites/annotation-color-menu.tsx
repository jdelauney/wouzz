import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import type { AnnotationColor } from "@/shared/lib/recording-api";
import { cn } from "@/shared/lib/utils";

const COLUMNS = 6;
/** Les flèches déplacent le choix : cran dans la rangée, ou d'une rangée à l'autre. */
const MOVES: Record<string, number> = {
  ArrowRight: 1,
  ArrowLeft: -1,
  ArrowDown: COLUMNS,
  ArrowUp: -COLUMNS,
};

/** La pastille visée par une touche de déplacement, bornée à la liste ; `null` pour toute autre touche. */
function targetIndex(key: string, index: number, count: number): number | null {
  const last = count - 1;
  if (key === "Home") return 0;
  if (key === "End") return last;
  const move = MOVES[key];
  if (move === undefined) return null;
  return Math.min(Math.max(index + move, 0), last);
}

interface AnnotationColorMenuProps {
  current: AnnotationColor;
  palette: AnnotationColor[];
  /** Le choix part au cœur ; la promesse échoue s'il le refuse (la liste reste alors ouverte). */
  onChoose: (colorId: string) => Promise<void>;
}

// La pastille de couleur des annotations (bouton) et sa liste : une grille compacte de 6 × 2 pastilles
// de 20 px, qui tient sous la pilule dans la fenêtre de 360 × 128 px. La liste se place par rapport à la
// pilule (premier ancêtre positionné), pas à la pastille, pour ne jamais dépasser de la fenêtre.
export function AnnotationColorMenu({
  current,
  palette,
  onChoose,
}: AnnotationColorMenuProps) {
  const [isOpen, setIsOpen] = useState(false);
  const rootRef = useRef<HTMLSpanElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const swatchRefs = useRef<Array<HTMLButtonElement | null>>([]);

  // À l'ouverture, le focus va sur la couleur courante ; Échap, un clic ailleurs ou la perte du focus
  // de la fenêtre ferment sans rien changer.
  useEffect(() => {
    if (!isOpen) return;
    const currentIndex = palette.findIndex((color) => color.id === current.id);
    swatchRefs.current[Math.max(currentIndex, 0)]?.focus();
    const closeOnOutsidePress = (event: PointerEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) setIsOpen(false);
    };
    const closeOnBlur = () => setIsOpen(false);
    document.addEventListener("pointerdown", closeOnOutsidePress);
    window.addEventListener("blur", closeOnBlur);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutsidePress);
      window.removeEventListener("blur", closeOnBlur);
    };
  }, [isOpen, current.id, palette]);

  const close = () => {
    setIsOpen(false);
    triggerRef.current?.focus();
  };

  const choose = (colorId: string) => {
    onChoose(colorId)
      .then(close)
      .catch((error) => {
        console.error("barre d'enregistrement : couleur non changée", error);
      });
  };

  const handleKeyDown = (
    event: KeyboardEvent<HTMLButtonElement>,
    index: number,
  ) => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    const target = targetIndex(event.key, index, palette.length);
    if (target === null) return;
    event.preventDefault();
    swatchRefs.current[target]?.focus();
  };

  const triggerLabel = `Couleur des annotations : ${current.label}`;
  return (
    <span ref={rootRef} className="contents">
      <button
        ref={triggerRef}
        type="button"
        title={triggerLabel}
        aria-label={triggerLabel}
        aria-haspopup="true"
        aria-expanded={isOpen}
        onClick={() => setIsOpen((wasOpen) => !wasOpen)}
        className="mx-1 grid size-6 flex-none cursor-pointer place-items-center rounded-full p-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
      >
        {/* Liseré clair pour rester lisible, même en blanc, sur le fond de la barre. */}
        <span
          aria-hidden="true"
          className="size-4 rounded-full border border-(--texte-secondaire)"
          style={{ backgroundColor: current.hex }}
        />
      </button>
      {isOpen && (
        <div
          role="radiogroup"
          aria-label="Couleur des annotations"
          className="absolute top-[calc(100%+6px)] left-1/2 z-10 grid -translate-x-1/2 grid-cols-6 gap-1 rounded-(--rayon-controle) bg-(--surface-relevee) p-1.5 [box-shadow:var(--ombre-flottante)]"
        >
          {palette.map((color, index) => {
            const isCurrent = color.id === current.id;
            return (
              // biome-ignore lint/a11y/useSemanticElements: pastille de couleur en grille, sans équivalent natif
              <button
                key={color.id}
                ref={(element) => {
                  swatchRefs.current[index] = element;
                }}
                type="button"
                role="radio"
                aria-checked={isCurrent}
                aria-label={color.label}
                title={color.label}
                tabIndex={isCurrent ? 0 : -1}
                onClick={() => choose(color.id)}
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
      )}
    </span>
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
