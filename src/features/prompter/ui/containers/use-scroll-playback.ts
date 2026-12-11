// Le défilement du prompteur : une avancée de 0 (début du texte à la ligne de lecture) à 1 (fin du texte
// à la ligne de lecture), à vitesse constante. Durée totale = nombre de mots / vitesse choisie, donc la
// vitesse moyenne vaut la vitesse en mots par minute. Le décalage s'écrit directement dans le style de
// l'élément à chaque image : pas de rendu React 60 fois par seconde.

import { useCallback, useEffect, useRef, useState } from "react";

const MS_PER_MINUTE = 60_000;
/** Une image trop tardive (onglet figé, fenêtre cachée) ne fait pas sauter le texte. */
const MAX_FRAME_MS = 100;

type ScrollPlaybackOptions = {
  wordCount: number;
  /** Mots par minute. */
  speedWpm: number;
};

/** Le nombre de mots : suites de caractères séparées par des espaces ou des sauts de ligne. */
export function countWords(text: string): number {
  return text.split(/\s+/).filter((word) => word !== "").length;
}

export function useScrollPlayback({
  wordCount,
  speedWpm,
}: ScrollPlaybackOptions) {
  // L'élément est donné par une fonction de référence : la vue « Lire » le monte et le démonte.
  const [textElement, setTextElement] = useState<HTMLElement | null>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isFinished, setIsFinished] = useState(false);
  const progress = useRef(0);
  // Part du texte parcourue par milliseconde ; relue à chaque image, donc changer la vitesse en
  // lecture ne fait pas sauter le texte : l'avancée déjà faite est gardée.
  const progressPerMs = useRef(0);

  useEffect(() => {
    progressPerMs.current = speedWpm / (Math.max(wordCount, 1) * MS_PER_MINUTE);
  }, [speedWpm, wordCount]);

  const applyOffset = useCallback(() => {
    if (textElement === null) return;
    const offset = -progress.current * textElement.offsetHeight;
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

  useEffect(() => {
    if (!isPlaying) return;
    let last = performance.now();
    let frame = 0;
    const tick = (now: number) => {
      const elapsed = Math.min(now - last, MAX_FRAME_MS);
      last = now;
      progress.current = Math.min(
        1,
        progress.current + elapsed * progressPerMs.current,
      );
      applyOffset();
      if (progress.current >= 1) {
        setIsPlaying(false);
        setIsFinished(true);
        return;
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [isPlaying, applyOffset]);

  const pause = useCallback(() => setIsPlaying(false), []);

  /** Retour au début, en pause. */
  const restart = useCallback(() => {
    progress.current = 0;
    setIsPlaying(false);
    setIsFinished(false);
    applyOffset();
  }, [applyOffset]);

  /** Lecture / pause ; à la fin du texte, repart du début. */
  const toggle = useCallback(() => {
    if (isFinished) {
      progress.current = 0;
      applyOffset();
      setIsFinished(false);
      setIsPlaying(true);
      return;
    }
    setIsPlaying((wasPlaying) => !wasPlaying);
  }, [isFinished, applyOffset]);

  return {
    textRef: setTextElement,
    isPlaying,
    isFinished,
    toggle,
    pause,
    restart,
  };
}
