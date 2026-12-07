import { formatChrono } from "@/shared/lib/format-chrono";
import { cn } from "@/shared/lib/utils";
import "../recording.css";

const MIC_LABEL_ACTIVE = "Micro actif";
const MIC_LABEL_MUTED = "Sans voix";
const SYSTEM_SOUND_LABEL = "Son du PC enregistré";

interface RecordingPillProps {
  elapsedSeconds: number;
  /** La vidéo porte-t-elle la voix ? Sinon l'icône du micro est barrée. */
  hasVoice: boolean;
  /** La vidéo porte-t-elle le son du PC ? Alors une icône de haut-parleur le dit. */
  hasSystemSound?: boolean;
  isStopping: boolean;
  onStop: () => void;
}

// Présentation seule : la pilule « Pilule compacte » de la maquette retenue (v1) : poignée, voyant
// violet qui pulse, REC, chrono, icône du micro (barrée et grisée quand la vidéo est sans voix, comme
// la classe `est-coupe` de la maquette) et bouton « Arrêter ».
export function RecordingPill({
  elapsedSeconds,
  hasVoice,
  hasSystemSound = false,
  isStopping,
  onStop,
}: RecordingPillProps) {
  const micLabel = hasVoice ? MIC_LABEL_ACTIVE : MIC_LABEL_MUTED;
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
        title={micLabel}
        role="img"
        aria-label={micLabel}
        className={cn(
          "relative mx-0.5 inline-flex items-center justify-center",
          hasVoice
            ? "text-(--texte-secondaire)"
            : "text-(--desactive-texte) after:absolute after:h-0.5 after:w-[18px] after:-rotate-45 after:bg-current after:content-['']",
        )}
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
      {hasSystemSound && (
        <span
          data-tauri-drag-region
          title={SYSTEM_SOUND_LABEL}
          role="img"
          aria-label={SYSTEM_SOUND_LABEL}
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
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="M11 5 6 9H3v6h3l5 4V5z" />
            <path d="M15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13" />
          </svg>
        </span>
      )}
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
