import { useEffect, useRef } from "react";
import {
  commandForKey,
  type ShortcutAction,
} from "@/features/prompter/domain/keymap";

/** Champs où la saisie doit primer sur les raccourcis. */
function isTyping(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return (
    tag === "INPUT" ||
    tag === "TEXTAREA" ||
    tag === "SELECT" ||
    target.isContentEditable
  );
}

/** Sur un bouton, Espace appartient au bouton (il déclenche son clic) : pas de double geste. */
function isSpaceOnButton(event: KeyboardEvent): boolean {
  return event.key === " " && event.target instanceof HTMLButtonElement;
}

/** Les touches du prompteur (voir `commandForKey`), sauf dans un champ de saisie. */
export function useKeyboardShortcuts(
  wpm: number,
  onAction: (action: ShortcutAction) => void,
): void {
  const handler = useRef(onAction);
  handler.current = onAction;

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (isTyping(event.target) || isSpaceOnButton(event)) return;

      const action = commandForKey(event, { wpm });
      if (!action) return;

      event.preventDefault();
      handler.current(action);
    }

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [wpm]);
}
