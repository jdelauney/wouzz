import { PROMPTER_RANGES } from "@/shared/lib/prompter-preferences-api";

/** Ce qu'une touche ou un bouton demande au prompteur. */
export type ShortcutAction =
  | { kind: "toggle" }
  | { kind: "reset" }
  | { kind: "setSpeed"; wpm: number }
  | { kind: "seekLine"; delta: number }
  | { kind: "seekSection"; sectionId: string }
  | { kind: "toggleFullscreen" }
  | { kind: "toggleMirror" };

// Mêmes bornes et même pas que les Réglages et le cœur.
export const SPEED_STEP = PROMPTER_RANGES.wpm.step;
export const MIN_WPM = PROMPTER_RANGES.wpm.min;
export const MAX_WPM = PROMPTER_RANGES.wpm.max;

export type KeyLike = {
  key: string;
  ctrlKey?: boolean;
  altKey?: boolean;
  metaKey?: boolean;
};

/**
 * Les sauts de section utilisent la sentinelle "+1" / "-1" : la table de touches
 * ne connaît pas le document, c'est l'appelant qui résout la section voisine.
 */
export function commandForKey(
  event: KeyLike,
  context: { wpm: number },
): ShortcutAction | null {
  if (event.ctrlKey || event.altKey || event.metaKey) return null;

  const clampSpeed = (wpm: number) => Math.max(MIN_WPM, Math.min(MAX_WPM, wpm));

  switch (event.key) {
    case " ":
      return { kind: "toggle" };
    case "ArrowUp":
      return { kind: "setSpeed", wpm: clampSpeed(context.wpm + SPEED_STEP) };
    case "ArrowDown":
      return { kind: "setSpeed", wpm: clampSpeed(context.wpm - SPEED_STEP) };
    case "ArrowRight":
      return { kind: "seekLine", delta: 1 };
    case "ArrowLeft":
      return { kind: "seekLine", delta: -1 };
    case "PageDown":
      return { kind: "seekSection", sectionId: "+1" };
    case "PageUp":
      return { kind: "seekSection", sectionId: "-1" };
    case "Home":
      return { kind: "reset" };
    case "F11":
      return { kind: "toggleFullscreen" };
    case "m":
    case "M":
      return { kind: "toggleMirror" };
    default:
      return null;
  }
}
