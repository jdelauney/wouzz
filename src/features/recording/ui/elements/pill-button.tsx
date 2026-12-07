import type { ReactNode } from "react";
import { cn } from "@/shared/lib/utils";

interface PillButtonProps {
  /** Ce que lisent les lecteurs d'écran et l'infobulle native. */
  label: string;
  onClick: () => void;
  disabled?: boolean;
  /** Classes en plus (par exemple `peer`, pour l'infobulle voisine). */
  className?: string;
  children: ReactNode;
}

// Le bouton rond de la pilule (« Pause », « Reprendre », « Arrêter ») : même fond, mêmes états au
// survol, au focus et à la pression, comme le bouton « Arrêter » de la maquette retenue.
export function PillButton({
  label,
  onClick,
  disabled = false,
  className,
  children,
}: PillButtonProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      aria-label={label}
      className={cn(
        "grid size-(--cible) flex-none cursor-pointer place-items-center rounded-full bg-(--surface-relevee) p-0 text-(--texte) transition-[background-color,transform] duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--graphite-700) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) focus-visible:[box-shadow:0_0_0_6px_var(--graphite-950)] active:scale-[0.97] active:bg-(--surface-relevee) disabled:cursor-default disabled:opacity-60",
        className,
      )}
    >
      {children}
    </button>
  );
}
