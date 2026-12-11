// La rubrique « Sous-titres » avec sa donnée : le style lu à l'ouverture, puis gardé par le cœur à chaque
// choix (liste, bouton, pastille) ou au relâchement du curseur. L'aperçu suit le style local ; si le cœur
// refuse ou n'écrit pas, la page remet le style qu'il garde et le dit.

import { useCallback, useEffect, useRef, useState } from "react";
import { CaptionsStyleSection } from "@/features/settings/ui/sections/captions-style-section";
import {
  type CaptionStyle,
  fetchCaptionStyle,
  type PaletteEntry,
  saveCaptionStyle,
} from "@/shared/lib/settings-api";

const READ_FAILED = "Le style des sous-titres n'a pas pu être lu.";
const SAVE_FAILED = "Le style des sous-titres n'a pas pu être gardé.";

function useCaptionStyle() {
  const [style, setStyle] = useState<CaptionStyle | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  // Le dernier style montré : le relâchement du curseur garde celui-ci, sans attendre un nouveau rendu.
  const latest = useRef<CaptionStyle | null>(null);

  const show = useCallback((next: CaptionStyle) => {
    latest.current = next;
    setStyle(next);
  }, []);

  useEffect(() => {
    fetchCaptionStyle()
      .then(show)
      .catch((error: unknown) => {
        console.error("réglages : style des sous-titres illisible", error);
        setProblem(READ_FAILED);
      });
  }, [show]);

  const keep = useCallback(
    (next: CaptionStyle) => {
      setProblem(null);
      saveCaptionStyle(next)
        .then(show)
        .catch((error: unknown) => {
          console.error("réglages : style des sous-titres refusé", error);
          setProblem(SAVE_FAILED);
          fetchCaptionStyle().then(show, () => undefined);
        });
    },
    [show],
  );

  const change = useCallback(
    (next: CaptionStyle) => {
      show(next);
      keep(next);
    },
    [show, keep],
  );

  const commit = useCallback(() => {
    if (latest.current) keep(latest.current);
  }, [keep]);

  return { style, problem, preview: show, change, commit };
}

type CaptionsPaneProps = { palette: readonly PaletteEntry[] };

export function CaptionsPane({ palette }: CaptionsPaneProps) {
  const { style, problem, preview, change, commit } = useCaptionStyle();
  return (
    <>
      {style && (
        <CaptionsStyleSection
          style={style}
          palette={palette}
          onChange={change}
          onPreview={preview}
          onCommit={commit}
        />
      )}
      {problem && (
        <p role="alert" className="mt-4 text-sm text-(--erreur)">
          {problem}
        </p>
      )}
    </>
  );
}
