import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import "./recording-bar.css";

// Nom de l'événement envoyé par le cœur quand la capture tourne (voir `control_windows.rs`).
const RECORDING_STARTED_EVENT = "recording-started";
const TICK_MILLISECONDS = 250;
const SECONDS_PER_MINUTE = 60;

/** Chrono « 04:12 » : minutes et secondes écoulées, en chasse fixe. */
export function formatChrono(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  const rest = seconds % SECONDS_PER_MINUTE;
  return `${String(minutes).padStart(2, "0")}:${String(rest).padStart(2, "0")}`;
}

/** Secondes écoulées depuis `startedAt` (millisecondes depuis 1970), remises à jour en continu. */
function useElapsedSeconds(startedAt: number | null): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (startedAt === null) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), TICK_MILLISECONDS);
    return () => clearInterval(timer);
  }, [startedAt]);
  return startedAt === null ? 0 : (now - startedAt) / 1000;
}

interface RecordingPillProps {
  elapsedSeconds: number;
  isStopping: boolean;
  onStop: () => void;
}

// Présentation seule : la pilule « Pilule compacte » de la maquette retenue (v1) : poignée, voyant
// violet qui pulse, REC, chrono, icône du micro (état neutre : US-005 l'animera) et bouton « Arrêter ».
function RecordingPill({
  elapsedSeconds,
  isStopping,
  onStop,
}: RecordingPillProps) {
  return (
    <div
      role="toolbar"
      aria-label="Barre d'enregistrement Wouzz, déplaçable à la souris"
      data-tauri-drag-region
      className="bar-pill relative inline-flex h-(--cible) cursor-grab items-center rounded-full bg-(--surface) pl-1 text-(--texte) transition-transform duration-(--duree-rapide) ease-(--courbe-entree) select-none [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)] active:-translate-y-0.5 active:cursor-grabbing"
    >
      <span
        data-tauri-drag-region
        aria-hidden="true"
        title="Déplacer la barre"
        className="bar-handle grid h-(--cible) w-6 place-items-center"
      />
      <span
        data-tauri-drag-region
        aria-hidden="true"
        className="mr-2 ml-1 size-2.5 rounded-full bg-(--accent) [animation:pulse_2.4s_ease-in-out_infinite]"
      />
      <span
        data-tauri-drag-region
        className="text-sm leading-none font-semibold tracking-[0.06em] text-(--accent)"
      >
        REC
      </span>
      <span
        data-tauri-drag-region
        role="timer"
        className="mr-3 ml-2 min-w-[5ch] font-mono text-base leading-none font-medium text-(--texte) tabular-nums"
      >
        <span className="sr-only">Durée enregistrée </span>
        {formatChrono(elapsedSeconds)}
      </span>
      <span
        data-tauri-drag-region
        title="Micro actif"
        role="img"
        aria-label="Micro actif"
        className="relative mx-0.5 inline-flex items-center justify-center text-(--texte-secondaire)"
      >
        <svg
          viewBox="0 0 24 24"
          width="16"
          height="16"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          aria-hidden="true"
        >
          <rect x="9" y="3" width="6" height="11" rx="3" />
          <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
        </svg>
      </span>
      <button
        type="button"
        onClick={onStop}
        disabled={isStopping}
        aria-label="Arrêter l'enregistrement (Ctrl + Maj + R)"
        className="peer grid size-(--cible) flex-none cursor-pointer place-items-center rounded-full bg-(--surface-relevee) p-0 text-(--texte) transition-[background-color,transform] duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--graphite-700) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) focus-visible:[box-shadow:0_0_0_6px_var(--graphite-950)] active:scale-[0.97] active:bg-(--surface-relevee) disabled:cursor-default disabled:opacity-60"
      >
        <span aria-hidden="true" className="size-3 rounded-[2px] bg-current" />
      </button>
      {/* Infobulle : au survol ou au focus clavier de « Arrêter » seulement */}
      <span
        aria-hidden="true"
        className="absolute top-[calc(100%+var(--spacing)*3)] left-1/2 hidden w-max max-w-[calc(100vw-2rem)] -translate-x-1/2 flex-wrap items-center gap-2 rounded-(--rayon-controle) bg-(--surface-relevee) px-3 py-2 text-sm leading-[1.2] whitespace-normal text-(--texte) peer-hover:inline-flex peer-focus-visible:inline-flex [box-shadow:var(--ombre-flottante)]"
      >
        Arrêter l'enregistrement
        <kbd className="font-mono text-[0.8125rem] leading-none font-medium whitespace-nowrap text-(--texte-secondaire)">
          Ctrl + Maj + R
        </kbd>
      </span>
    </div>
  );
}

// Orchestration : attend le départ de la capture (envoyé par le cœur), fait tourner le chrono et
// demande l'arrêt au cœur. Fenêtre de contrôle : protégée de la capture, jamais dans la vidéo.
export function RecordingBar() {
  const [startedAt, setStartedAt] = useState<number | null>(null);
  const [isStopping, setIsStopping] = useState(false);
  const elapsedSeconds = useElapsedSeconds(startedAt);

  useEffect(() => {
    let isCancelled = false;
    let unlisten: (() => void) | undefined;
    // L'écouteur se pose avant de prévenir le cœur : il ne montre la barre (et n'envoie le départ)
    // qu'ensuite, donc aucun départ n'est manqué.
    listen<number>(RECORDING_STARTED_EVENT, (event) =>
      setStartedAt(event.payload),
    )
      .then((stopListening) => {
        if (isCancelled) {
          stopListening();
          return;
        }
        unlisten = stopListening;
        return invoke("window_ready");
      })
      .catch((error) => {
        console.error("barre d'enregistrement : démarrage impossible", error);
      });
    return () => {
      isCancelled = true;
      unlisten?.();
    };
  }, []);

  const stop = () => {
    setIsStopping(true);
    invoke("stop_recording").catch((error) => {
      console.error("barre d'enregistrement : arrêt impossible", error);
      setIsStopping(false);
    });
  };

  // Avant le départ, rien à montrer : la pilule apparaît (avec son animation) quand le cœur
  // montre la fenêtre.
  if (startedAt === null) return null;

  return (
    <main className="flex h-screen w-screen items-start justify-center pt-3">
      <RecordingPill
        elapsedSeconds={elapsedSeconds}
        isStopping={isStopping}
        onStop={stop}
      />
    </main>
  );
}
