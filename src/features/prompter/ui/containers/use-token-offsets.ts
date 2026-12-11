import { useCallback, useEffect, useRef, useState } from "react";

export type TokenOffsets = {
  /** Ref callback à poser sur le span du token d'index donné. */
  register(index: number): (el: HTMLElement | null) => void;
  /** Décalage vertical mesuré, en px, relatif au conteneur de contenu. */
  offsetOf(index: number): number;
  contentRef: React.RefObject<HTMLDivElement | null>;
  remeasure(): void;
};

export function useTokenOffsets(deps: unknown[]): TokenOffsets {
  const contentRef = useRef<HTMLDivElement | null>(null);
  const elements = useRef(new Map<number, HTMLElement>());
  const offsets = useRef<number[]>([]);
  const [, force] = useState(0);

  const remeasure = useCallback(() => {
    const conteneur = contentRef.current;
    if (!conteneur) return;

    // Mesuré par rectangles, et non par `offsetTop`. `offsetTop` est relatif à
    // l'ancêtre POSITIONNÉ le plus proche, pas au conteneur de contenu : dès
    // qu'un calque positionné s'intercale — le surligneur au scope bloc
    // enveloppe les spans mesurés — les décalages s'effondrent vers zéro et le
    // prompteur remonte au début du script. La différence de deux rectangles
    // est insensible au translate3d du défilement, qui les décale tous deux.
    const origine = conteneur.getBoundingClientRect().top;
    const next: number[] = [];
    for (const [index, el] of elements.current) {
      next[index] = el.getBoundingClientRect().top - origine;
    }
    offsets.current = next;
    force((n) => n + 1);
  }, []);

  /**
   * Un callback stable PAR INDEX. Renvoyer une nouvelle closure à chaque rendu
   * ferait détacher puis rattacher toutes les refs à chaque re-rendu — et comme
   * un redimensionnement provoque justement un re-rendu, faire glisser le bord
   * d'une fenêtre reconstruirait la table entière à chaque image, pour un script
   * qui peut compter des milliers de mots.
   */
  const registrars = useRef(
    new Map<number, (el: HTMLElement | null) => void>(),
  );

  const register = useCallback((index: number) => {
    const known = registrars.current.get(index);
    if (known) return known;

    const attach = (el: HTMLElement | null) => {
      if (el) elements.current.set(index, el);
      else elements.current.delete(index);
    };

    registrars.current.set(index, attach);
    return attach;
  }, []);

  const offsetOf = useCallback(
    (index: number) => offsets.current[index] ?? 0,
    [],
  );

  // Remesure après chaque changement de contenu ou de réglage typographique.
  useEffect(() => {
    remeasure();
    // biome-ignore lint/correctness/useExhaustiveDependencies: la liste de dépendances vient de l'appelant
  }, deps);

  // Remesure sur redimensionnement : la largeur pilote le retour à la ligne,
  // donc la position verticale de tous les tokens qui suivent.
  useEffect(() => {
    const node = contentRef.current;
    if (!node || typeof ResizeObserver === "undefined") return;

    const observer = new ResizeObserver(() => remeasure());
    observer.observe(node);
    return () => observer.disconnect();
  }, [remeasure]);

  // Les polices web décalent la mise en page en arrivant : on remesure ensuite.
  useEffect(() => {
    const fonts = (
      document as Document & { fonts?: { ready: Promise<unknown> } }
    ).fonts;
    if (!fonts) return;
    let annule = false;
    void fonts.ready.then(() => {
      if (!annule) remeasure();
    });
    return () => {
      annule = true;
    };
  }, [remeasure]);

  return { register, offsetOf, contentRef, remeasure };
}
