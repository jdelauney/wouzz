import { type KeyboardEvent, useCallback, useEffect, useRef } from "react";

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

/**
 * Navigation au clavier d'une grille de pastilles : focus initial sur la pastille courante, flèches,
 * Début et Fin pour se déplacer, Échap pour fermer (écouté sur le document, donc même si le focus a été
 * perdu par un clic dans la marge de la grille).
 */
export function useSwatchNavigation(
  count: number,
  currentIndex: number,
  onClose: () => void,
) {
  const swatchRefs = useRef<Array<HTMLButtonElement | null>>([]);

  useEffect(() => {
    swatchRefs.current[Math.max(currentIndex, 0)]?.focus();
  }, [currentIndex]);

  useEffect(() => {
    const closeOnEscape = (event: globalThis.KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    // Phase de capture : Échap ferme la liste avant tout autre écouteur de la fenêtre.
    document.addEventListener("keydown", closeOnEscape, true);
    return () => document.removeEventListener("keydown", closeOnEscape, true);
  }, [onClose]);

  const setSwatchRef = useCallback(
    (index: number) => (element: HTMLButtonElement | null) => {
      swatchRefs.current[index] = element;
    },
    [],
  );

  const handleKeyDown = (
    event: KeyboardEvent<HTMLButtonElement>,
    index: number,
  ) => {
    const target = targetIndex(event.key, index, count);
    if (target === null) return;
    event.preventDefault();
    swatchRefs.current[target]?.focus();
  };

  return { setSwatchRef, handleKeyDown };
}
