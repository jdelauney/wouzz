// La hauteur disponible d'un élément (zone de lecture), suivie quand la fenêtre change de taille.

import { type RefObject, useLayoutEffect, useState } from "react";

/** Hauteur en px de l'élément, 0 tant qu'elle n'est pas mesurée. */
export function useElementHeight(ref: RefObject<HTMLElement | null>): number {
  const [height, setHeight] = useState(0);

  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    setHeight(element.clientHeight);
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => setHeight(element.clientHeight));
    observer.observe(element);
    return () => observer.disconnect();
  }, [ref]);

  return height;
}
