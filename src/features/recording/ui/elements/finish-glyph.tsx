import type { ReactNode } from "react";

export type FinishGlyphName =
  | "play"
  | "folder"
  | "close"
  | "alert"
  | "warning"
  | "check";

// Les pictogrammes de la fenêtre de fin, recopiés de la maquette (grille de 16 ou de 18).
const GLYPHS: Record<FinishGlyphName, { box: number; shapes: ReactNode }> = {
  play: {
    box: 18,
    shapes: <path d="M5.5 3.8v10.4L14 9z" fill="currentColor" />,
  },
  folder: {
    box: 18,
    shapes: (
      <path
        d="M2.5 5V14h13V6.5H9L7.5 5z"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
    ),
  },
  close: {
    box: 16,
    shapes: (
      <path
        d="M3.5 3.5l9 9M12.5 3.5l-9 9"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
      />
    ),
  },
  alert: {
    box: 16,
    shapes: (
      <>
        <circle
          cx="8"
          cy="8"
          r="6.5"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
        />
        <path
          d="M8 4.5v4.2M8 11v.1"
          stroke="currentColor"
          strokeWidth="1.6"
          strokeLinecap="round"
        />
      </>
    ),
  },
  check: {
    box: 16,
    shapes: (
      <path
        d="M3 8.5l3.2 3L13 4.5"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    ),
  },
  warning: {
    box: 16,
    shapes: (
      <>
        <path
          d="M8 1.8l6.6 11.7H1.4z"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
          strokeLinejoin="round"
        />
        <path
          d="M8 6.2v3.3M8 11.6v.1"
          stroke="currentColor"
          strokeWidth="1.6"
          strokeLinecap="round"
        />
      </>
    ),
  },
};

interface FinishGlyphProps {
  name: FinishGlyphName;
  /** Une classe `size-…` est obligatoire : sans elle, un SVG s'affiche en 300 × 150. */
  className: string;
}

// Pictogramme décoratif : caché aux lecteurs d'écran, le texte voisin porte le sens.
export function FinishGlyph({ name, className }: FinishGlyphProps) {
  const { box, shapes } = GLYPHS[name];
  return (
    <svg
      viewBox={`0 0 ${box} ${box}`}
      aria-hidden="true"
      className={`shrink-0 ${className}`}
    >
      {shapes}
    </svg>
  );
}
