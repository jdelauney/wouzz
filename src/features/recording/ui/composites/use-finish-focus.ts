import { useEffect, useRef } from "react";

interface FinishFocusOptions {
  isFinalizing: boolean;
  isMissing: boolean;
  /** Le dernier renommage a réussi. */
  isRenamed: boolean;
}

// Où va le focus dans la fenêtre de fin. Vidéo prête : dans le nom, sélectionné (la première touche
// le remplace). Vidéo introuvable : au seul bouton qui reste. Après un renommage réussi : sur « Ouvrir ».
export function useFinishFocus({
  isFinalizing,
  isMissing,
  isRenamed,
}: FinishFocusOptions) {
  const mainActionRef = useRef<HTMLButtonElement>(null);
  const nameRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (isFinalizing) return;
    if (isMissing) {
      mainActionRef.current?.focus();
      return;
    }
    nameRef.current?.focus();
    nameRef.current?.select();
  }, [isFinalizing, isMissing]);

  useEffect(() => {
    if (isRenamed) mainActionRef.current?.focus();
  }, [isRenamed]);

  return { mainActionRef, nameRef };
}
