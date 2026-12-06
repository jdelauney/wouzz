import type { ReactNode } from "react";

export type GlyphName =
  | "wouzz"
  | "ring"
  | "click"
  | "keyboard"
  | "microphone"
  | "video"
  | "check"
  | "microphone-off"
  | "blocked"
  | "external"
  | "refresh"
  | "close"
  | "arrow-right"
  | "arrow-left";

// Les pictogrammes de la maquette (trait de 1,75 sur une grille de 24), recopiés tels quels.
const GLYPHS: Record<GlyphName, ReactNode> = {
  wouzz: (
    <>
      <circle cx="12" cy="12" r="8" />
      <circle cx="12" cy="12" r="2.5" fill="currentColor" stroke="none" />
    </>
  ),
  ring: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M10 8.5l6 3.2-2.6.9-1.2 2.6z" />
    </>
  ),
  click: (
    <>
      <path d="M10 10l9 3.6-4 1.4-1.5 4z" />
      <path d="M4 4l2 2M9 2.5v2.5M2.5 9H5" />
    </>
  ),
  keyboard: (
    <>
      <rect x="2.5" y="6" width="19" height="12" rx="2" />
      <path d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M7.5 14h9" />
    </>
  ),
  microphone: (
    <>
      <rect x="9" y="3" width="6" height="11" rx="3" />
      <path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M9 21h6" />
    </>
  ),
  video: (
    <>
      <rect x="2.5" y="6" width="13.5" height="12" rx="2" />
      <path d="M16 10.5l5.5-3v9l-5.5-3" />
    </>
  ),
  check: <path d="M5 12.5l4.5 4.5L19 7.5" />,
  "microphone-off": (
    <>
      <rect x="9" y="3" width="6" height="11" rx="3" />
      <path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M9 21h6M4 4l16 16" />
    </>
  ),
  blocked: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M5.6 5.6l12.8 12.8" />
    </>
  ),
  external: (
    <path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5" />
  ),
  refresh: <path d="M20 11a8 8 0 1 0-2.3 5.7M20 4.5V11h-6.5" />,
  close: <path d="M6.5 6.5l11 11M17.5 6.5l-11 11" />,
  "arrow-right": <path d="M5 12h14M13 6l6 6-6 6" />,
  "arrow-left": <path d="M19 12H5M11 6l-6 6 6 6" />,
};

interface GlyphProps {
  name: GlyphName;
  /** Classes de couleur et, si besoin, une classe `size-…` ; sans elle, la taille est de 1,25 rem. */
  className?: string;
}

const DEFAULT_SIZE = "size-5";
// Une classe `size-…` dans `className` remplace la taille par défaut : sans taille, le SVG ferait 300 × 150.
const SIZE_CLASS = /(^|\s)size-/;

// Pictogramme décoratif : caché aux lecteurs d'écran, le texte voisin porte le sens.
export function Glyph({ name, className = "" }: GlyphProps) {
  const sizeClass = SIZE_CLASS.test(className) ? "" : DEFAULT_SIZE;
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className={`shrink-0 ${sizeClass} ${className}`}
    >
      {GLYPHS[name]}
    </svg>
  );
}
