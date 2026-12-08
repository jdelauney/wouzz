import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

interface RevertOriginDialogProps {
  onConfirm: () => void;
  onCancel: () => void;
}

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Présentation seule : la confirmation du retour au texte d'origine, qui écrase les corrections de
// l'éditeur (même celles déjà enregistrées, tant que « Enregistrer » n'a pas réécrit le fichier).
// « Annuler » prend le focus : le geste par défaut ne perd rien. Échap vaut « Annuler » (écran qui l'emploie).
export function RevertOriginDialog({
  onConfirm,
  onCancel,
}: RevertOriginDialogProps) {
  return (
    <div className="absolute inset-0 grid place-items-center rounded-(--rayon-carte) bg-black/40 p-6">
      <div
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="revert-title"
        aria-describedby="revert-text"
        className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
      >
        <h2 id="revert-title" className="text-lg leading-tight font-semibold">
          Revenir au texte d'origine ?
        </h2>
        <p
          id="revert-text"
          className="text-sm leading-normal text-(--texte-secondaire)"
        >
          Les textes de la transcription de départ remplacent toutes vos
          corrections dans l'éditeur. Le fichier de sous-titres ne change que
          quand vous cliquez sur « Enregistrer ».
        </p>
        <div className="flex flex-wrap justify-end gap-2">
          <Button
            type="button"
            variant="ghost"
            autoFocus
            onClick={onCancel}
            className={BUTTON_CLASSES}
          >
            Annuler
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={onConfirm}
            className={BUTTON_CLASSES}
          >
            Revenir au texte d'origine
          </Button>
        </div>
      </div>
    </div>
  );
}
