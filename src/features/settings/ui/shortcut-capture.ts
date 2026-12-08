import type { ShortcutKeys } from "@/shared/lib/shortcuts-api";

// Ce que la page tire d'une touche pressée pendant « Pressez votre raccourci… » : seulement les
// modificateurs et le code de touche virtuel. Le cœur valide la combinaison (liste blanche) : la page ne
// décide pas de ce qui est permis, elle n'envoie rien d'autre.

export type CaptureResult =
  | { kind: "cancel" }
  | { kind: "wait" }
  | { kind: "keys"; keys: ShortcutKeys };

/** Les touches qui ne sont que des modificateurs : la capture attend la touche qui les accompagne. */
const MODIFIER_KEYS = new Set(["Control", "Shift", "Alt", "AltGraph", "Meta"]);

type PressedKey = Pick<
  KeyboardEvent,
  "key" | "keyCode" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey"
>;

/**
 * Échap annule ; un modificateur seul attend la suite ; sinon la combinaison est envoyée au cœur.
 * `keyCode` est le code de touche virtuel de Windows (celui de `RegisterHotKey`), qui suit la disposition du
 * clavier : A est A sur AZERTY comme sur QWERTY.
 */
export function readCapture(event: PressedKey): CaptureResult {
  if (event.key === "Escape") return { kind: "cancel" };
  if (MODIFIER_KEYS.has(event.key)) return { kind: "wait" };
  return {
    kind: "keys",
    keys: {
      ctrl: event.ctrlKey,
      alt: event.altKey,
      shift: event.shiftKey,
      win: event.metaKey,
      key: event.keyCode,
    },
  };
}
