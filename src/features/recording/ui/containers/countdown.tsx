import { useEffect, useState, useSyncExternalStore } from "react";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { CountdownDigits } from "../composites/countdown-digits";

const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";
const FIRST_DIGIT = 3;
const LAST_DIGIT = 1;
const DIGIT_MILLISECONDS = 1000;

function subscribeToReducedMotion(onChange: () => void): () => void {
  const query = window.matchMedia(REDUCED_MOTION_QUERY);
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

function prefersReducedMotion(): boolean {
  return window.matchMedia(REDUCED_MOTION_QUERY).matches;
}

/** Chiffre du compte à rebours : 3, puis 2, puis 1 toutes les secondes, et il reste sur 1. */
function useCountdownDigit(isActive: boolean): number {
  const [digit, setDigit] = useState(FIRST_DIGIT);
  useEffect(() => {
    if (!isActive) return;
    setDigit(FIRST_DIGIT);
    const timer = setInterval(
      () => setDigit((current) => Math.max(LAST_DIGIT, current - 1)),
      DIGIT_MILLISECONDS,
    );
    return () => clearInterval(timer);
  }, [isActive]);
  return digit;
}

// Compte à rebours « 3, 2, 1 » au centre de l'écran qui va être enregistré (US-004).
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, elle n'est jamais dans la vidéo.
// Avec « Réduire les animations », theme.css coupe toute animation : les chiffres s'affichent alors
// l'un après l'autre par un minuteur, sans transition.
export function Countdown() {
  const isReducedMotion = useSyncExternalStore(
    subscribeToReducedMotion,
    prefersReducedMotion,
  );
  const digit = useCountdownDigit(isReducedMotion);

  // Le cœur montre la fenêtre (et attend 3 secondes) une fois ce contenu chargé.
  useEffect(() => {
    notifyWindowReady().catch((error) => {
      console.error("compte à rebours : le cœur n'a pas été prévenu", error);
    });
  }, []);

  return (
    <main className="grid h-screen w-screen place-items-center">
      <CountdownDigits fixedDigit={isReducedMotion ? digit : null} />
    </main>
  );
}
