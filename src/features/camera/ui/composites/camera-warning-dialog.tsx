import { CAMERA_MESSAGES, type CameraProblem } from "@/shared/lib/camera-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

interface CameraWarningDialogProps {
  problem: CameraProblem;
  onClose: () => void;
  onOpenSettings: () => void;
}

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Présentation seule : « titre, texte, boutons à droite », comme l'avertissement du micro. Le bouton
// principal prend le focus ; « Ouvrir les paramètres de la caméra » n'existe que pour l'accès refusé.
// Échap ferme : c'est l'écran qui l'emploie qui le gère.
export function CameraWarningDialog({
  problem,
  onClose,
  onOpenSettings,
}: CameraWarningDialogProps) {
  const { title, text } = CAMERA_MESSAGES[problem];
  const isAccessDenied = problem === "access-denied";
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="camera-warning-title"
      aria-describedby="camera-warning-text"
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
          strokeLinejoin="round"
          aria-hidden="true"
          className="shrink-0 text-(--alerte)"
        >
          <path d="M15 10l5-3v10l-5-3M3 7h12v10H3zM3 3l18 18" />
        </svg>
        <h1
          id="camera-warning-title"
          className="text-lg leading-tight font-semibold"
        >
          {title}
        </h1>
      </div>
      <p
        id="camera-warning-text"
        className="text-sm leading-normal text-(--texte-secondaire)"
      >
        {text}
      </p>
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          type="button"
          variant={isAccessDenied ? "outline" : "default"}
          autoFocus={!isAccessDenied}
          onClick={onClose}
          className={BUTTON_CLASSES}
        >
          Fermer
        </Button>
        {isAccessDenied && (
          <Button
            type="button"
            autoFocus
            onClick={onOpenSettings}
            className={BUTTON_CLASSES}
          >
            Ouvrir les paramètres de la caméra
          </Button>
        )}
      </div>
    </div>
  );
}
