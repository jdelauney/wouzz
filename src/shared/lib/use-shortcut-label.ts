import { useEffect, useState } from "react";
import {
  fetchShortcutLabel,
  type ShortcutActionId,
} from "@/shared/lib/shortcuts-api";

/**
 * Le raccourci en vigueur d'une action, écrit en clair. Tant que le cœur n'a pas répondu (ou s'il ne
 * répond pas), le raccourci d'origine s'affiche : jamais de libellé vide.
 */
export function useShortcutLabel(
  action: ShortcutActionId,
  origin: string,
): string {
  const [label, setLabel] = useState(origin);
  useEffect(() => {
    let isCancelled = false;
    fetchShortcutLabel(action)
      .then((fresh) => {
        if (!isCancelled) setLabel(fresh);
      })
      .catch(() => {
        // Hors de Wouzz (tests) ou sans réponse : le raccourci d'origine reste affiché.
      });
    return () => {
      isCancelled = true;
    };
  }, [action]);
  return label;
}
