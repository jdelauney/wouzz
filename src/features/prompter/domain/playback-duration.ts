import type { Document } from "@/features/prompter/domain/markdown-types";

/**
 * Convertit une quantité de poids en millisecondes.
 * Un wpm nul ou négatif renvoie 0 plutôt qu'un infini : un réglage aberrant ne
 * doit pas se propager en NaN dans tout l'affichage.
 */
export function estimateMs(weight: number, wpm: number): number {
  if (wpm <= 0 || weight <= 0) return 0;
  return (weight / wpm) * 60_000;
}

export type DocumentDuration = {
  totalMs: number;
  sections: Array<{ id: string; title: string; ms: number }>;
};

export function documentDuration(doc: Document, wpm: number): DocumentDuration {
  return {
    totalMs: estimateMs(doc.totalWeight, wpm),
    sections: doc.sections.map((s) => ({
      id: s.id,
      title: s.title,
      ms: estimateMs(s.weight, wpm),
    })),
  };
}

export function remainingMs(
  doc: Document,
  wordProgress: number,
  wpm: number,
): number {
  return estimateMs(doc.totalWeight - wordProgress, wpm);
}
