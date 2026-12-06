import type { ComponentProps } from "react";

type FinishButtonVariant = "primary" | "secondary" | "quiet";

// Les trois boutons de la maquette : « primary » (la seule action principale, couleur d'accent),
// « secondary » sur surface avec contour, « quiet » discret jusqu'au survol. Inactif : gris.
const VARIANTS: Record<FinishButtonVariant, string> = {
  primary:
    "border-0 bg-(--accent) text-(--texte-sur-accent) hover:enabled:bg-(--accent-survol) active:enabled:bg-(--accent-actif)",
  secondary:
    "border border-(--contour) bg-(--surface) text-(--texte) hover:enabled:bg-(--surface-relevee) active:enabled:bg-(--filet)",
  quiet:
    "border-0 bg-transparent px-3 text-(--texte) hover:enabled:bg-(--surface-relevee)",
};

const BASE =
  "inline-flex min-h-(--cible) cursor-pointer items-center justify-center gap-2 rounded-(--rayon-controle) px-4 text-base leading-none font-medium whitespace-nowrap transition-[background-color,transform] duration-(--duree-rapide) ease-(--courbe-entree) hover:enabled:-translate-y-px active:enabled:scale-[0.98] disabled:cursor-not-allowed disabled:bg-(--desactive-fond) disabled:text-(--desactive-texte)";

interface FinishButtonProps extends ComponentProps<"button"> {
  variant: FinishButtonVariant;
}

export function FinishButton({
  variant,
  className = "",
  type = "button",
  ...props
}: FinishButtonProps) {
  return (
    <button
      type={type}
      className={`${BASE} ${VARIANTS[variant]} ${className}`}
      {...props}
    />
  );
}
