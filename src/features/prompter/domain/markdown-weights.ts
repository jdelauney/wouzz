import type {
  Document,
  Token,
} from "@/features/prompter/domain/markdown-types";

/**
 * Supplément de pause selon ce qui suit un mot, en « mots » de lecture.
 * ADDITIF, et non multiplicatif : une pause de fin de phrase dure le temps
 * qu'elle dure, que le mot qui la précède soit court ou long.
 * Valeurs empiriques, à ajuster à l'usage : elles vivent ici et nulle part ailleurs.
 */
export const PAUSES = {
  plain: 0,
  /** Suivi de , ; : */
  soft: 0.3,
  /** Suivi de . ? ! … */
  hard: 0.8,
  /** Dernier mot d'un bloc. */
  paragraphEnd: 1.4,
  /** Dernier mot avant un titre. */
  beforeHeading: 2.0,
} as const;

/**
 * Un « mot » au sens des mots par minute vaut conventionnellement cinq
 * caractères. Un mot de dix caractères prend donc deux fois plus de temps
 * qu'un mot de cinq — sans quoi le surligneur karaoké, qui balaie la largeur
 * du mot dans le temps qui lui est alloué, accélère visiblement sur les mots
 * longs et paraît saccadé.
 */
export const CHARS_PER_WORD = 5;

/**
 * Bornes du coût de longueur. Sans plancher, « à » passerait en un seizième de
 * seconde ; sans plafond, un mot composé à rallonge figerait la lecture.
 */
export const LENGTH_BOUNDS = { min: 0.6, max: 3 } as const;

/** Poids de base d'un mot, tiré de sa seule longueur. */
export function lengthWeight(text: string): number {
  const brut = text.length / CHARS_PER_WORD;
  return Math.max(LENGTH_BOUNDS.min, Math.min(LENGTH_BOUNDS.max, brut));
}

const SOFT = /[,;:]$/;
const HARD = /[.?!…]$/;

/** Supplément de pause dû après ce token. */
export function pauseAfter(
  token: Token,
  isBlockEnd: boolean,
  isBeforeHeading: boolean,
): number {
  if (isBeforeHeading) return PAUSES.beforeHeading;
  if (isBlockEnd) return PAUSES.paragraphEnd;
  if (HARD.test(token.text)) return PAUSES.hard;
  if (SOFT.test(token.text)) return PAUSES.soft;
  return PAUSES.plain;
}

function weightOf(
  token: Token,
  isBlockEnd: boolean,
  isBeforeHeading: boolean,
): number {
  if (!token.spoken) return 0;
  return (
    lengthWeight(token.text) + pauseAfter(token, isBlockEnd, isBeforeHeading)
  );
}

/**
 * Recalcule tous les poids, puis les totaux du document et des sections.
 * Renvoie un nouveau Document ; l'entrée n'est pas modifiée.
 */
export function applyWeights(doc: Document): Document {
  const blockEnds = new Set<number>();
  const beforeHeadings = new Set<number>();

  doc.blocks.forEach((block, index) => {
    const [, end] = block.tokenRange;
    if (end === block.tokenRange[0]) return;
    const last = end - 1;
    const next = doc.blocks[index + 1];
    if (next?.kind === "heading") beforeHeadings.add(last);
    else blockEnds.add(last);
  });

  const tokens = doc.tokens.map((token, index) => ({
    ...token,
    weight: weightOf(token, blockEnds.has(index), beforeHeadings.has(index)),
  }));

  const sumRange = ([from, to]: [number, number]) =>
    tokens.slice(from, to).reduce((sum, t) => sum + t.weight, 0);

  return {
    ...doc,
    tokens,
    sections: doc.sections.map((s) => ({
      ...s,
      weight: sumRange(s.tokenRange),
    })),
    totalWeight: tokens.reduce((sum, t) => sum + t.weight, 0),
  };
}
