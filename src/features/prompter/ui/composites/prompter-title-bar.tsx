// La barre de titre du prompteur (fenêtre sans bordure de Windows) : le titre, qui sert de poignée
// pour déplacer la fenêtre, et la croix.

type PrompterTitleBarProps = {
  onClose: () => void;
};

export function PrompterTitleBar({ onClose }: PrompterTitleBarProps) {
  return (
    <header className="flex h-11 items-center justify-between border-b border-(--filet) bg-(--surface) pl-4">
      <span
        data-tauri-drag-region
        className="flex-1 self-stretch text-sm leading-[2.75rem] font-medium"
      >
        Prompteur
      </span>
      <button
        type="button"
        aria-label="Fermer le prompteur"
        title="Fermer"
        onClick={onClose}
        className="grid h-11 w-[2.875rem] cursor-pointer place-items-center text-(--texte-secondaire) transition-[background-color,color] duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--surface-relevee) hover:text-(--texte) focus-visible:outline-2 focus-visible:-outline-offset-3 focus-visible:outline-(--focus)"
      >
        <svg
          aria-hidden="true"
          width="16"
          height="16"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.75"
          strokeLinecap="round"
        >
          <path d="M6 6l12 12M18 6L6 18" />
        </svg>
      </button>
    </header>
  );
}
