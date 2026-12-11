import { useCallback, useEffect, useRef, useState } from "react";
import type { EngineHandle } from "@/features/prompter/ui/containers/use-engine";

export type WheelOverrideOptions = {
  engine: EngineHandle;
  /** Pixels de molette correspondant à un mot de progression. */
  pixelsPerWord: number;
  resumeAfterMs?: number;
};

export function useWheelOverride({
  engine,
  pixelsPerWord,
  resumeAfterMs = 2000,
}: WheelOverrideOptions) {
  const [isOverriding, setOverriding] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  /** Vrai si la lecture tournait avant que l'utilisateur ne touche la molette. */
  const wasPlaying = useRef(false);
  /**
   * Le geste est suivi dans des refs, pas dans l'état React. Un pavé tactile
   * émet plusieurs événements de molette par image, tous avant le rendu
   * suivant : lire `isOverriding` ou `engine.snapshot` les verrait figés, et
   * chaque cran repartirait de la même base. Le texte n'avancerait alors que
   * d'un cran par image au lieu de suivre le geste.
   */
  const enCours = useRef(false);
  const position = useRef(0);

  useEffect(
    () => () => {
      if (timer.current !== null) clearTimeout(timer.current);
    },
    [],
  );

  const onWheel = useCallback(
    (event: React.WheelEvent) => {
      event.preventDefault();

      if (!enCours.current) {
        enCours.current = true;
        wasPlaying.current = engine.snapshot.state === "playing";
        position.current = engine.snapshot.wordProgress;
        engine.pause();
        setOverriding(true);
      }

      position.current += event.deltaY / pixelsPerWord;
      engine.seekWord(position.current);

      if (timer.current !== null) clearTimeout(timer.current);
      timer.current = setTimeout(() => {
        enCours.current = false;
        setOverriding(false);
        // Reprendre une lecture que l'utilisateur avait volontairement arrêtée
        // serait une trahison : on ne relance que ce qui tournait.
        if (wasPlaying.current) engine.play();
      }, resumeAfterMs);
    },
    [engine, pixelsPerWord, resumeAfterMs],
  );

  return { onWheel, isOverriding };
}
