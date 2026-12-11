import type { ReactNode } from "react";
import { pickContrastColor } from "@/features/prompter/domain/color-contrast";

export type HighlightBarProps = {
  fill: string;
  /** "auto" pour dériver la couleur de la luminance du remplissage. */
  textOnFill: string;
  /** Part remplie, entre 0 et 1. */
  fraction: number;
  /** Couleur du texte hors remplissage. */
  textColor: string;
  children: ReactNode;
};

export function HighlightBar({
  fill,
  textOnFill,
  fraction,
  textColor,
  children,
}: HighlightBarProps) {
  // `Number.isFinite` avant le clamp : Math.max et Math.min propagent NaN, et
  // `inset(0 NaN% 0 0)` est une déclaration invalide que le navigateur ignore
  // en silence. Le remplissage resterait alors affiché en entier, quelle que
  // soit la progression.
  const sain = Number.isFinite(fraction) ? fraction : 0;
  const reste = Math.round((1 - Math.max(0, Math.min(1, sain))) * 100);
  const clip = `inset(0 ${reste}% 0 0)`;
  const overColor =
    textOnFill === "auto" ? pickContrastColor(fill) : textOnFill;

  return (
    <span className="relative inline-block">
      <span
        data-role="fill"
        aria-hidden
        className="absolute inset-0 rounded-[0.15em]"
        style={{ backgroundColor: fill, clipPath: clip }}
      />
      {/*
        `whitespace-pre` sur LES DEUX calques de texte, pas seulement sur celui
        du dessus : c'est le seul moyen que les espaces se comportent pareil des
        deux côtés. Sinon, dès que le contenu compte plus d'un mot — le cas du
        surlignage de bloc — les deux copies se replient différemment et le
        découpage cesse d'être aligné au pixel.
        `relative` est également porteur : sans lui, ce calque n'est pas
        positionné et le rectangle de remplissage, lui, le serait — il passerait
        donc par-dessus le texte au lieu de rester derrière.
      */}
      <span className="relative whitespace-pre" style={{ color: textColor }}>
        {children}
      </span>
      <span
        data-role="text-on-fill"
        aria-hidden
        className="absolute inset-0 whitespace-pre"
        style={{ color: overColor, clipPath: clip }}
      >
        {children}
      </span>
    </span>
  );
}
