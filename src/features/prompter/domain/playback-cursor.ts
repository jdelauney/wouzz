import type { Document } from "@/features/prompter/domain/markdown-types";

export type Cursor = {
  tokenIndex: number;
  /** Part du token courant déjà parcourue, entre 0 et 1. */
  fraction: number;
};

/** Poids cumulés. `cum[i]` est le poids atteint juste avant le token `i`. */
export function cumulativeWeights(doc: Document): number[] {
  const cum = new Array<number>(doc.tokens.length + 1);
  cum[0] = 0;
  for (let i = 0; i < doc.tokens.length; i += 1) {
    cum[i + 1] = cum[i] + doc.tokens[i].weight;
  }
  return cum;
}

export function weightAtToken(cum: number[], tokenIndex: number): number {
  return cum[tokenIndex + 1] - cum[tokenIndex];
}

export function resolveCursor(
  doc: Document,
  cum: number[],
  wordProgress: number,
): Cursor {
  const n = doc.tokens.length;
  if (n === 0) return { tokenIndex: 0, fraction: 0 };

  const clamped = Math.max(0, Math.min(wordProgress, cum[n]));

  // Plus grand index i tel que cum[i] <= clamped.
  let lo = 0;
  let hi = n - 1;
  let found = 0;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (cum[mid] <= clamped) {
      found = mid;
      lo = mid + 1;
    } else {
      hi = mid - 1;
    }
  }

  // Les tokens de poids nul partagent la valeur cumulée de leur voisin, et la
  // dichotomie renvoie toujours le DERNIER index de la série. En plein document
  // cela tombe déjà sur le mot suivant, mais si le document se termine par un
  // commentaire il n'y a pas de suivant : on recule jusqu'au dernier mot
  // réellement prononcé.
  let index = found;
  while (index > 0 && weightAtToken(cum, index) === 0) index -= 1;

  const weight = weightAtToken(cum, index);
  const fraction =
    weight > 0 ? Math.min(1, (clamped - cum[index]) / weight) : 0;

  return { tokenIndex: index, fraction };
}

export function sectionStartWeight(
  doc: Document,
  cum: number[],
  sectionId: string,
): number {
  const section = doc.sections.find((s) => s.id === sectionId);
  if (!section) return 0;
  return cum[section.tokenRange[0]];
}
