import { Glyph } from "../elements/glyph";

interface OnboardingTitleBarProps {
  /** Réponse en cours d'envoi : la croix attend pour ne partir qu'une fois. */
  isBusy: boolean;
  onClose: () => void;
}

// Texte lu par les lecteurs d'écran et infobulle : dit ce que la croix fait vraiment.
const CLOSE_LABEL =
  "Fermer l'accueil (Wouzz se ferme, l'accueil reviendra au prochain lancement)";
const CLOSE_TOOLTIP = "Fermer : Wouzz se ferme";

// La barre de titre de la fenêtre (sans bordure de Windows) : la marque, qui sert de poignée pour
// déplacer la fenêtre, et la croix.
export function OnboardingTitleBar({
  isBusy,
  onClose,
}: OnboardingTitleBarProps) {
  return (
    <header className="flex h-11 items-center justify-between border-b border-(--filet) bg-(--surface) pl-4">
      <span
        data-tauri-drag-region
        className="flex flex-1 items-center gap-2 self-stretch text-sm leading-none font-medium"
      >
        <Glyph
          name="wouzz"
          className="pointer-events-none size-5 text-(--accent)"
        />
        <span className="pointer-events-none">Wouzz</span>
      </span>
      <button
        type="button"
        aria-label={CLOSE_LABEL}
        title={CLOSE_TOOLTIP}
        disabled={isBusy}
        onClick={onClose}
        className="group/close grid h-11 w-[2.875rem] cursor-pointer place-items-center text-(--texte-secondaire) transition-[background-color,color] duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--erreur-fond) hover:text-(--texte) focus-visible:outline-2 focus-visible:-outline-offset-3 focus-visible:outline-(--focus)"
      >
        <Glyph
          name="close"
          className="size-4 transition-transform duration-(--duree-rapide) group-active/close:scale-90"
        />
      </button>
    </header>
  );
}
