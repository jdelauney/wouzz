import type { ComponentProps } from "react";

type ActionButtonVariant = "secondary" | "quiet";

// Les deux boutons secondaires de l'accueil (maquette) : « secondary » sur surface avec contour,
// « quiet » discret, sans fond jusqu'au survol.
const VARIANTS: Record<ActionButtonVariant, string> = {
  secondary:
    "border-(--contour) bg-(--surface) px-4 text-(--texte) hover:bg-(--surface-relevee)",
  quiet:
    "border-transparent bg-transparent px-3 text-(--texte-secondaire) hover:bg-(--surface) hover:text-(--texte)",
};

const BASE =
  "inline-flex h-(--cible) cursor-pointer items-center justify-center gap-2 rounded-(--rayon-controle) border text-sm font-medium whitespace-nowrap transition-[background-color,color,transform] duration-(--duree-rapide) ease-(--courbe-entree) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) active:scale-[0.98]";

interface ActionButtonProps extends ComponentProps<"button"> {
  variant?: ActionButtonVariant;
}

export function ActionButton({
  variant = "secondary",
  className = "",
  type = "button",
  ...props
}: ActionButtonProps) {
  return (
    <button
      type={type}
      className={`${BASE} ${VARIANTS[variant]} ${className}`}
      {...props}
    />
  );
}
