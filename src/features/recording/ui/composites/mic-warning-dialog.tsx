import type { MicWarningKind } from "@/shared/lib/recording-api";
import { Button } from "@/shared/ui/button";
import "../recording.css";

interface MicWarningDialogProps {
  kind: MicWarningKind;
  /** Réponse en cours d'envoi : les boutons attendent pour qu'elle ne parte qu'une fois. */
  isAnswering: boolean;
  onRecordWithoutVoice: () => void;
  onOpenSettings: () => void;
  onCancel: () => void;
}

// Les textes des deux variantes : aucun nom de périphérique, aucun code d'erreur.
const WARNINGS: Record<MicWarningKind, { title: string; text: string }> = {
  "no-microphone": {
    title: "Aucun micro trouvé",
    text: "Branchez un micro puis relancez l'enregistrement, ou enregistrez cette vidéo sans voix.",
  },
  "access-denied": {
    title: "Windows bloque le micro",
    text: "Pour enregistrer votre voix, autorisez les applications de bureau à utiliser le micro dans les paramètres de confidentialité de Windows, puis relancez l'enregistrement. Vous pouvez aussi enregistrer cette vidéo sans voix.",
  },
};

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Présentation seule : la boîte de dialogue « titre, texte, bouton principal à droite ». Le bouton
// principal prend le focus à l'ouverture ; Échap vaut « Annuler » (géré par l'écran qui l'emploie).
export function MicWarningDialog({
  kind,
  isAnswering,
  onRecordWithoutVoice,
  onOpenSettings,
  onCancel,
}: MicWarningDialogProps) {
  const { title, text } = WARNINGS[kind];
  const isAccessDenied = kind === "access-denied";
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="mic-warning-title"
      aria-describedby="mic-warning-text"
      className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <div className="flex items-center gap-3">
        <svg
          viewBox="0 0 24 24"
          width="24"
          height="24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          aria-hidden="true"
          className="shrink-0 text-(--alerte)"
        >
          <rect x="9" y="3" width="6" height="11" rx="3" />
          <path d="M5 11a7 7 0 0 0 14 0M12 18v3M3 3l18 18" />
        </svg>
        <h1
          id="mic-warning-title"
          className="text-lg leading-tight font-semibold"
        >
          {title}
        </h1>
      </div>
      <p
        id="mic-warning-text"
        className="text-sm leading-normal text-(--texte-secondaire)"
      >
        {text}
      </p>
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
          variant={isAccessDenied ? "outline" : "default"}
          disabled={isAnswering}
          onClick={onRecordWithoutVoice}
          autoFocus={!isAccessDenied}
          className={BUTTON_CLASSES}
        >
          Enregistrer sans voix
        </Button>
        {isAccessDenied && (
          <Button
            type="button"
            disabled={isAnswering}
            onClick={onOpenSettings}
            autoFocus
            className={BUTTON_CLASSES}
          >
            Ouvrir les paramètres du micro
          </Button>
        )}
      </div>
    </div>
  );
}
