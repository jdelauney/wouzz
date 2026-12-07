// Les boutons d'enregistrement du panneau : « Enregistrer » ou « Arrêter », et « Pause » ou « Reprendre »
// pendant un enregistrement. Présentation seule : les clics remontent par `onToggleRecording` et
// `onTogglePause`, et le container envoie la demande au cœur.

import { Button } from "@/shared/ui/button";

const ACTION_BUTTON =
  "h-(--cible) w-full cursor-pointer justify-center px-3 text-sm";

type RecordingButtonsProps = {
  isRecording: boolean;
  isPaused: boolean;
  onToggleRecording: () => void;
  onTogglePause: () => void;
};

export function RecordingButtons({
  isRecording,
  isPaused,
  onToggleRecording,
  onTogglePause,
}: RecordingButtonsProps) {
  return (
    <div className="flex flex-col gap-2">
      <Button
        type="button"
        className={`${ACTION_BUTTON} bg-(--accent) text-(--texte-sur-accent) hover:bg-(--accent-survol) active:bg-(--accent-actif)`}
        onClick={onToggleRecording}
      >
        {isRecording ? "Arrêter" : "Enregistrer"}
      </Button>
      {isRecording ? (
        <Button
          type="button"
          variant="outline"
          className={ACTION_BUTTON}
          onClick={onTogglePause}
        >
          {isPaused ? "Reprendre" : "Pause"}
        </Button>
      ) : null}
    </div>
  );
}
