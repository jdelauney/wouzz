// La rubrique « Enregistrement » : le dossier des vidéos. Le bouton « Choisir un dossier… » demande au cœur
// d'ouvrir la boîte de Windows ; la page n'envoie jamais un chemin. « Rétablir » ramène `Vidéos\Wouzz`.
// Le dossier n'est pris qu'au prochain enregistrement. Un dossier refusé (non inscriptible) est dit par un
// message, l'ancien dossier reste.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { Button } from "@/shared/ui/button";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";
const DEFAULT_FOLDER = "Vidéos\\Wouzz";

type RecordingSectionProps = {
  /** Le dossier choisi ; `null` : `Vidéos\Wouzz`. */
  folder: string | null;
  /** La boîte « Choisir un dossier » est ouverte : le bouton attend. */
  isPicking: boolean;
  onPick: () => void;
  onReset: () => void;
};

export function RecordingSection({
  folder,
  isPicking,
  onPick,
  onReset,
}: RecordingSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
        <span className="text-sm text-(--texte)">Dossier des vidéos</span>
        <span
          data-testid="video-folder"
          className="min-w-0 break-all text-sm text-(--texte-secondaire)"
        >
          {folder ?? DEFAULT_FOLDER}
        </span>
      </div>
      <p className="text-xs text-(--texte-secondaire)">
        Pris au prochain enregistrement.
      </p>
      <div className="mt-2 flex gap-2">
        <Button
          type="button"
          variant="outline"
          disabled={isPicking}
          onClick={onPick}
          className={BUTTON_CLASSES}
        >
          Choisir un dossier…
        </Button>
        <Button
          type="button"
          variant="outline"
          onClick={onReset}
          className={BUTTON_CLASSES}
        >
          Rétablir
        </Button>
      </div>
    </div>
  );
}
