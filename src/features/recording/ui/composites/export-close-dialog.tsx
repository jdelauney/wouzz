import { type RefObject, useEffect, useRef, useState } from "react";
import { Button } from "@/shared/ui/button";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

interface ExportCloseDialogProps {
  /** Où va le focus si l'élément qui l'avait n'existe plus (export fini pendant la question). */
  fallbackFocusRef: RefObject<HTMLButtonElement | null>;
  onKeepExporting: () => void;
  onCancelAndClose: () => void;
}

// Prend le focus à l'ouverture et le rend à la fermeture. L'élément d'origine est relevé pendant le
// premier affichage, avant que le reste de la carte devienne inerte et le perde.
function useDialogFocus(fallbackRef: RefObject<HTMLButtonElement | null>) {
  const firstRef = useRef<HTMLButtonElement>(null);
  const [previous] = useState(() => document.activeElement);

  useEffect(() => {
    firstRef.current?.focus();
    const fallback = fallbackRef.current;
    return () => {
      const isUsable =
        previous instanceof HTMLElement &&
        previous !== document.body &&
        previous.isConnected;
      (isUsable ? previous : fallback)?.focus();
    };
  }, [previous, fallbackRef]);

  return firstRef;
}

// Présentation seule : la confirmation avant de fermer pendant un export. « Continuer l'export » prend
// le focus : le geste par défaut ne perd rien. Échap vaut « Continuer » (géré par l'écran).
export function ExportCloseDialog({
  fallbackFocusRef,
  onKeepExporting,
  onCancelAndClose,
}: ExportCloseDialogProps) {
  const keepRef = useDialogFocus(fallbackFocusRef);
  return (
    <div className="absolute inset-0 grid place-items-center rounded-(--rayon-carte) bg-black/40 p-5">
      <div
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="export-close-title"
        aria-describedby="export-close-text"
        className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-5 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
      >
        <h2
          id="export-close-title"
          className="text-lg leading-tight font-semibold"
        >
          Annuler l'export ?
        </h2>
        <p
          id="export-close-text"
          className="text-sm leading-normal text-(--texte-secondaire)"
        >
          Fermer cette fenêtre arrête l'export : la vidéo exportée ne sera pas
          créée. La vidéo d'origine reste intacte.
        </p>
        <div className="flex flex-wrap justify-end gap-2">
          <Button
            ref={keepRef}
            type="button"
            variant="ghost"
            onClick={onKeepExporting}
            className={BUTTON_CLASSES}
          >
            Continuer l'export
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={onCancelAndClose}
            className={BUTTON_CLASSES}
          >
            Annuler l'export et fermer
          </Button>
        </div>
      </div>
    </div>
  );
}
