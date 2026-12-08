import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

interface UnsavedCorrectionsDialogProps {
  /** L'enregistrement est en cours : les boutons attendent pour qu'il ne parte qu'une fois. */
  isSaving: boolean;
  onSave: () => void;
  onDiscard: () => void;
  onKeepEditing: () => void;
}

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Présentation seule : la boîte qui s'ouvre quand on ferme l'éditeur avec des corrections non
// enregistrées. « Enregistrer » prend le focus ; Échap vaut « Annuler » (géré par l'écran qui l'emploie).
export function UnsavedCorrectionsDialog({
  isSaving,
  onSave,
  onDiscard,
  onKeepEditing,
}: UnsavedCorrectionsDialogProps) {
  return (
    <div className="absolute inset-0 grid place-items-center rounded-(--rayon-carte) bg-black/40 p-6">
      <div
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="unsaved-title"
        aria-describedby="unsaved-text"
        className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
      >
        <h2 id="unsaved-title" className="text-lg leading-tight font-semibold">
          Enregistrer vos corrections ?
        </h2>
        <p
          id="unsaved-text"
          className="text-sm leading-normal text-(--texte-secondaire)"
        >
          Vos corrections ne sont pas enregistrées.
        </p>
        <div className="flex flex-wrap justify-end gap-2">
          <Button
            type="button"
            variant="ghost"
            disabled={isSaving}
            onClick={onKeepEditing}
            className={BUTTON_CLASSES}
          >
            Annuler
          </Button>
          <Button
            type="button"
            variant="outline"
            disabled={isSaving}
            onClick={onDiscard}
            className={BUTTON_CLASSES}
          >
            Ne pas enregistrer
          </Button>
          <Button
            type="button"
            autoFocus
            disabled={isSaving}
            onClick={onSave}
            className={BUTTON_CLASSES}
          >
            Enregistrer
          </Button>
        </div>
      </div>
    </div>
  );
}
