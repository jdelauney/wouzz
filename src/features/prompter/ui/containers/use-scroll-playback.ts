// Le défilement du prompteur côté page : le moteur (`ScrollPlayback`) décide de l'avancée, ce hook ne
// garde que la boucle d'images et le décalage, écrit directement dans le style de l'élément à chaque
// image : pas de rendu React 60 fois par seconde.

import { useCallback, useEffect, useRef, useState } from "react";
import { ScrollPlayback } from "@/features/prompter/domain/scroll-playback";

type ScrollPlaybackOptions = {
  wordCount: number;
  /** Mots par minute. */
  speedWpm: number;
};

export function useScrollPlayback({
  wordCount,
  speedWpm,
}: ScrollPlaybackOptions) {
  // L'élément est donné par une fonction de référence : la vue « Lire » le monte et le démonte.
  const [textElement, setTextElement] = useState<HTMLElement | null>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isFinished, setIsFinished] = useState(false);
  const engine = useRef<ScrollPlayback | null>(null);
  engine.current ??= new ScrollPlayback(wordCount, speedWpm);

  // Relue à chaque image : changer la vitesse en lecture garde l'avancée déjà faite.
  useEffect(() => {
    engine.current?.setSpeed(speedWpm);
    engine.current?.setWordCount(wordCount);
  }, [speedWpm, wordCount]);

  const applyOffset = useCallback(() => {
    if (textElement === null || engine.current === null) return;
    const offset = -engine.current.progress * textElement.offsetHeight;
    textElement.style.transform = `translate3d(0, ${offset}px, 0)`;
  }, [textElement]);

  // La taille du texte change la hauteur : l'avancée (une part) reste, le décalage se recalcule.
  useEffect(() => {
    if (textElement === null) return;
    applyOffset();
    const observer = new ResizeObserver(applyOffset);
    observer.observe(textElement);
    return () => observer.disconnect();
  }, [textElement, applyOffset]);

  /** Recopie l'état du moteur dans l'état React, pour l'affichage des boutons. */
  const syncState = useCallback(() => {
    setIsPlaying(engine.current?.isPlaying ?? false);
    setIsFinished(engine.current?.isFinished ?? false);
  }, []);

  useEffect(() => {
    if (!isPlaying) return;
    let last = performance.now();
    let frame = 0;
    const tick = (now: number) => {
      const playback = engine.current;
      if (playback === null) return;
      playback.advance(now - last);
      last = now;
      applyOffset();
      if (!playback.isPlaying) {
        syncState();
        return;
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [isPlaying, applyOffset, syncState]);

  const pause = useCallback(() => {
    engine.current?.pause();
    syncState();
  }, [syncState]);

  const restart = useCallback(() => {
    engine.current?.restart();
    applyOffset();
    syncState();
  }, [applyOffset, syncState]);

  const toggle = useCallback(() => {
    engine.current?.toggle();
    applyOffset();
    syncState();
  }, [applyOffset, syncState]);

  return {
    textRef: setTextElement,
    isPlaying,
    isFinished,
    toggle,
    pause,
    restart,
  };
}
