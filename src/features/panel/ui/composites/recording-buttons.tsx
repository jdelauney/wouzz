// Les boutons d'enregistrement du panneau : « Enregistrer » ou « Arrêter », et « Pause » ou « Reprendre »
// pendant un enregistrement. Deux composants, placés à deux endroits de la liste (« Pause » vient après
// les cases). Présentation seule : les clics remontent par `onToggleRecording` et `onTogglePause`, et le
// container envoie la demande au cœur.

import { Button } from "@/shared/ui/button";

const ACTION_BUTTON =
  "h-(--cible) w-full cursor-pointer justify-center px-3 text-sm";

type RecordButtonProps = {
  isRecording: boolean;
  onToggleRecording: () => void;
};

/** « Enregistrer », ou « Arrêter » pendant un enregistrement. */
export function RecordButton({
  isRecording,
  onToggleRecording,
}: RecordButtonProps) {
  return (
    <Button
      type="button"
      className={`${ACTION_BUTTON} bg-(--accent) text-(--texte-sur-accent) hover:bg-(--accent-survol) active:bg-(--accent-actif)`}
      onClick={onToggleRecording}
    >
      {isRecording ? "Arrêter" : "Enregistrer"}
    </Button>
  );
}

type PauseButtonProps = {
  isPaused: boolean;
  onTogglePause: () => void;
};

/** « Pause », ou « Reprendre » quand l'enregistrement est en pause. À afficher seulement pendant un enregistrement. */
export function PauseButton({ isPaused, onTogglePause }: PauseButtonProps) {
  return (
    <Button
      type="button"
      variant="outline"
      className={ACTION_BUTTON}
      onClick={onTogglePause}
    >
      {isPaused ? "Reprendre" : "Pause"}
    </Button>
  );
}
