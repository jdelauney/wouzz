import { invoke } from "@tauri-apps/api/core";
import { useEffect } from "react";
import "./recording-bar.css";

const DIGITS = [
  { value: 3, delaySeconds: 0 },
  { value: 2, delaySeconds: 1 },
  { value: 1, delaySeconds: 2 },
] as const;

// Compte à rebours « 3, 2, 1 » au centre de l'écran qui va être enregistré (US-004).
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, elle n'est jamais dans la vidéo.
export function Countdown() {
  // Le cœur montre la fenêtre (et attend 3 secondes) une fois ce contenu chargé.
  useEffect(() => {
    invoke("window_ready").catch((error) => {
      console.error("compte à rebours : le cœur n'a pas été prévenu", error);
    });
  }, []);

  return (
    <main className="grid h-screen w-screen place-items-center">
      <div
        role="status"
        aria-label="L'enregistrement commence dans 3 secondes"
        className="grid size-32 place-items-center rounded-full bg-(--surface) [box-shadow:var(--ombre-flottante)]"
      >
        {DIGITS.map(({ value, delaySeconds }) => (
          <span
            key={value}
            aria-hidden="true"
            className="col-start-1 row-start-1 font-mono text-7xl leading-none font-medium text-(--texte) opacity-0"
            style={{
              animation: `countdown-digit 3s var(--courbe-entree) ${delaySeconds}s 1`,
            }}
          >
            {value}
          </span>
        ))}
      </div>
    </main>
  );
}
