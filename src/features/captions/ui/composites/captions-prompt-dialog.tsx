import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

interface CaptionsPromptDialogProps {
  /** Le son du PC est dans la vidéo : il sera transcrit avec la voix. */
  hasPcSound: boolean;
  /** Réponse en cours d'envoi : les boutons attendent pour qu'elle ne parte qu'une fois. */
  isAnswering: boolean;
  onGenerate: () => void;
  onCancel: () => void;
}

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Présentation seule : « titre, texte, [avertissement], boutons à droite », comme les autres boîtes de
// dialogue de Wouzz. « Générer les sous-titres » prend le focus ; Échap vaut « Annuler » (géré par
// l'écran qui l'emploie).
export function CaptionsPromptDialog({
  hasPcSound,
  isAnswering,
  onGenerate,
  onCancel,
}: CaptionsPromptDialogProps) {
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="captions-prompt-title"
      aria-describedby="captions-prompt-text"
      className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <h1
        id="captions-prompt-title"
        className="text-lg leading-tight font-semibold"
      >
        Générer d'abord les sous-titres ?
      </h1>
      <p
        id="captions-prompt-text"
        className="text-sm leading-normal text-(--texte-secondaire)"
      >
        Cette vidéo n'a pas encore de sous-titres. Les générer d'abord ? Wouzz
        écoute le son de la vidéo sur votre PC, puis crée la version
        sous-titrée. Rien n'est envoyé sur Internet.
      </p>
      {hasPcSound && (
        <p
          role="note"
          className="text-sm leading-normal font-medium text-(--texte)"
        >
          Le son du PC a été enregistré avec cette vidéo : il sera transcrit en
          même temps que votre voix.
        </p>
      )}
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          type="button"
          variant="ghost"
          disabled={isAnswering}
          onClick={onCancel}
          className={BUTTON_CLASSES}
        >
          Annuler
        </Button>
        <Button
          type="button"
          autoFocus
          disabled={isAnswering}
          onClick={onGenerate}
          className={BUTTON_CLASSES}
        >
          Générer les sous-titres
        </Button>
      </div>
    </div>
  );
}
