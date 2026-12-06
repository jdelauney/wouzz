import { Glyph } from "../elements/glyph";

interface OnboardingFooterProps {
  /** Étape en cours : à la première, pas de « Précédent » ; à la dernière, « Terminer ». */
  isFirst: boolean;
  isLast: boolean;
  /** Réponse en cours d'envoi : les boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  onPrevious: () => void;
  onNext: () => void;
  onFinish: () => void;
}

const BUTTON_BASE =
  "inline-flex h-(--cible) cursor-pointer items-center justify-center gap-2 rounded-(--rayon-controle) border border-transparent font-medium whitespace-nowrap transition-[background-color,color,transform] duration-(--duree-rapide) ease-(--courbe-entree) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) active:scale-[0.98] disabled:cursor-not-allowed disabled:bg-(--desactive-fond) disabled:text-(--desactive-texte)";
const PRIMARY_BUTTON = `${BUTTON_BASE} group min-w-34 bg-(--accent) px-5 text-base text-(--texte-sur-accent) hover:-translate-y-px hover:bg-(--accent-survol) active:bg-(--accent-actif)`;
const QUIET_BUTTON = `${BUTTON_BASE} group bg-transparent px-3 text-sm text-(--texte-secondaire) hover:bg-(--surface) hover:text-(--texte)`;

/** Le bouton principal prend le focus dès qu'il apparaît (un `key` par étape le recrée). */
function focusOnMount(button: HTMLButtonElement | null) {
  button?.focus();
}

// Le pied de la fenêtre : « Précédent » discret à gauche, l'action principale violette à droite.
// Le bouton principal porte le focus à chaque étape (`key` le recrée) : Entrée fait avancer.
export function OnboardingFooter({
  isFirst,
  isLast,
  isBusy,
  onPrevious,
  onNext,
  onFinish,
}: OnboardingFooterProps) {
  return (
    <footer className="flex items-center gap-3 border-t border-(--filet) bg-(--fond) px-6 py-4">
      {!isFirst && (
        <button
          type="button"
          disabled={isBusy}
          onClick={onPrevious}
          className={QUIET_BUTTON}
        >
          <Glyph
            name="arrow-left"
            className="size-4 transition-transform duration-(--duree-rapide) group-hover:-translate-x-0.5"
          />
          Précédent
        </button>
      )}
      <div className="ml-auto flex">
        <button
          key={isLast ? "finish" : "next"}
          type="button"
          ref={focusOnMount}
          disabled={isBusy}
          onClick={isLast ? onFinish : onNext}
          className={PRIMARY_BUTTON}
        >
          {isLast ? "Terminer" : "Suivant"}
          {!isLast && (
            <Glyph
              name="arrow-right"
              className="transition-transform duration-(--duree-rapide) group-hover:translate-x-0.5"
            />
          )}
        </button>
      </div>
    </footer>
  );
}
