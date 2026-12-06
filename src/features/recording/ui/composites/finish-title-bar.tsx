import { FinishGlyph } from "../elements/finish-glyph";

interface FinishTitleBarProps {
  onClose: () => void;
}

// La barre de titre de la fenêtre (sans bordure de Windows) : la marque, le titre, et la croix.
export function FinishTitleBar({ onClose }: FinishTitleBarProps) {
  return (
    <header className="flex h-11 items-center border-b border-(--filet) pl-4">
      <p
        id="finish-title"
        className="flex flex-1 items-center gap-2 text-sm text-(--texte-secondaire)"
      >
        <span
          aria-hidden="true"
          className="size-3.5 rounded-full border-2 border-(--accent)"
        />
        Wouzz · Fin d'enregistrement
      </p>
      <button
        type="button"
        aria-label="Fermer la fenêtre de fin (Échap)"
        onClick={onClose}
        className="grid h-11 w-12 cursor-pointer place-items-center rounded-tr-(--rayon-carte) text-(--texte) transition-colors duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--surface-relevee) active:bg-(--filet) focus-visible:outline-offset-[-3px]"
      >
        <FinishGlyph name="close" className="size-4" />
      </button>
    </header>
  );
}
