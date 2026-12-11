import type { Document } from "@/features/prompter/domain/markdown-types";
import { cumulativeWeights } from "@/features/prompter/domain/playback-cursor";
import type { PrompterProgress } from "@/shared/lib/prompter-api";

/** Nombre de mots capturés avant la position. */
const BEFORE = 4;
/** Taille totale de la fenêtre de contexte. */
const WINDOW = 8;
/** En deçà de cette longueur, une correspondance partielle n'est plus fiable. */
const MIN_MATCH = 3;

/** Bornes du cœur (`prompter_progress.rs`), en caractères Unicode : au-delà, il refuse tout le document. */
const MAX_WORD_CHARS = 200;
const MAX_TITLE_CHARS = 500;

/** Coupe à `max` caractères Unicode (pas `length`, qui compte des unités UTF-16, comme le cœur ne le fait pas). */
function clip(text: string, max: number): string {
  const chars = Array.from(text);
  return chars.length <= max ? text : chars.slice(0, max).join("");
}

/**
 * Forme comparable d'un mot : minuscules, sans diacritiques, sans ponctuation.
 * Permet de retrouver une position même après une correction typographique.
 */
function normalize(word: string): string {
  return word
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .replace(/[^\p{L}\p{N}]/gu, "");
}

export function buildProgress(
  doc: Document,
  tokenIndex: number,
): PrompterProgress {
  const start = Math.max(0, tokenIndex - BEFORE);

  // On ne retient que les mots porteurs. Un token qui se normalise en chaîne
  // vide — un tiret cadratin isolé, par exemple — ne peut servir de repère, et
  // le garder décalerait l'offset entre l'écriture et la relecture, puisque la
  // relecture, elle, l'écarte forcément.
  const snippet: string[] = [];
  let offset = 0;

  doc.tokens.slice(start, start + WINDOW).forEach((token, i) => {
    if (normalize(token.text).length === 0) return;
    if (start + i < tokenIndex) offset += 1;
    snippet.push(clip(token.text, MAX_WORD_CHARS));
  });

  const owning = doc.sections.find(
    (s) => tokenIndex >= s.tokenRange[0] && tokenIndex < s.tokenRange[1],
  );

  return {
    wordIndex: tokenIndex,
    contextSnippet: snippet,
    contextOffset: offset,
    sectionTitle: clip(owning?.title ?? "", MAX_TITLE_CHARS),
  };
}

/** Cherche la séquence `needle` dans `haystack`. Renvoie -1 si absente. */
function indexOfSequence(haystack: string[], needle: string[]): number {
  if (needle.length === 0 || needle.length > haystack.length) return -1;

  for (let i = 0; i <= haystack.length - needle.length; i += 1) {
    let ok = true;
    for (let j = 0; j < needle.length; j += 1) {
      if (haystack[i + j] !== needle[j]) {
        ok = false;
        break;
      }
    }
    if (ok) return i;
  }
  return -1;
}

export type ResumePoint = {
  tokenIndex: number;
  via: "snippet" | "section" | "start";
};

export function findResumePoint(
  doc: Document,
  progress: PrompterProgress,
): ResumePoint {
  if (doc.tokens.length === 0) return { tokenIndex: 0, via: "start" };

  // Même règle de filtrage que dans `buildProgress`, sans quoi les deux côtés ne
  // parlent pas de la même chose. `kept` ramène une position dans le tableau
  // filtré vers l'index réel du token dans le document.
  const haystack: string[] = [];
  const kept: number[] = [];

  doc.tokens.forEach((token, index) => {
    // Même coupe que `buildProgress`, sinon un mot long ne se retrouverait jamais.
    const word = normalize(clip(token.text, MAX_WORD_CHARS));
    if (word.length === 0) return;
    haystack.push(word);
    kept.push(index);
  });

  const needle = progress.contextSnippet
    .map(normalize)
    .filter((w) => w.length > 0);

  // Fragment complet d'abord, puis raccourci par la fin : une édition en aval de
  // la position ne doit pas empêcher de la retrouver.
  for (let length = needle.length; length >= MIN_MATCH; length -= 1) {
    const at = indexOfSequence(haystack, needle.slice(0, length));
    if (at === -1) continue;
    // Au-delà, le mot cherché tombe hors du fragment qu'on vient de vérifier :
    // le retenir reviendrait à deviner.
    if (progress.contextOffset >= length) continue;

    const found = kept[at + progress.contextOffset] ?? doc.tokens.length - 1;
    return {
      tokenIndex: Math.min(found, doc.tokens.length - 1),
      via: "snippet",
    };
  }

  const section = doc.sections.find(
    (s) => clip(s.title, MAX_TITLE_CHARS) === progress.sectionTitle,
  );
  if (section && progress.sectionTitle.length > 0) {
    return { tokenIndex: section.tokenRange[0], via: "section" };
  }

  return { tokenIndex: 0, via: "start" };
}

/** Vrai si les deux positions disent la même chose (la lecture ne réécrit pas ce qui n'a pas bougé). */
export function sameProgress(
  a: PrompterProgress,
  b: PrompterProgress,
): boolean {
  return (
    a.wordIndex === b.wordIndex &&
    a.contextOffset === b.contextOffset &&
    a.sectionTitle === b.sectionTitle &&
    a.contextSnippet.length === b.contextSnippet.length &&
    a.contextSnippet.every((word, i) => word === b.contextSnippet[i])
  );
}

/**
 * Le poids où reprendre la lecture : la position gardée, retrouvée dans le texte (même retouché).
 * Un texte lu jusqu'à son dernier mot repart du début : reprendre sur le dernier mot ne laisserait
 * rien à lire.
 */
export function resumeWordProgress(
  doc: Document,
  progress: PrompterProgress,
): number {
  const { tokenIndex } = findResumePoint(doc, progress);
  let lastSpoken = doc.tokens.length - 1;
  while (lastSpoken >= 0 && !doc.tokens[lastSpoken].spoken) lastSpoken -= 1;
  if (lastSpoken < 0 || tokenIndex >= lastSpoken) return 0;
  return cumulativeWeights(doc)[tokenIndex];
}
