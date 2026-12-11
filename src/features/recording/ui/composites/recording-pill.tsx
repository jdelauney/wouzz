import { formatChrono } from "@/shared/lib/format-chrono";
import { cn } from "@/shared/lib/utils";
import { PillButton } from "../elements/pill-button";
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
  /** L'enregistrement est-il en pause ? Voyant ambre fixe, « PAUSE », chrono figé par l'appelant. */
  isPaused: boolean;
  isStopping: boolean;
  /** Le raccourci réglé dans « Raccourcis » pour arrêter, écrit en clair (lu par le container). */
  stopShortcut: string;
  /** La couleur courante des annotations ; `null` tant que le cœur n'a pas répondu (pas de pastille). */
  annotationColor?: { label: string; hex: string } | null;
  onPause: () => void;
  onResume: () => void;
  onStop: () => void;
}

// Présentation seule : la pilule « Pilule compacte » de la maquette retenue (v1) : poignée, voyant
// violet qui pulse, REC, chrono, bouton « Pause », icône du micro (barrée et grisée quand la vidéo est
// sans voix, comme la classe `est-coupe` de la maquette) et bouton « Arrêter ». En pause : voyant
// ambre fixe, « PAUSE », bouton « Reprendre » ; la pilule garde la même largeur.
export function RecordingPill({
  elapsedSeconds,
  hasVoice,
  hasSystemSound = false,
  isPaused,
  isStopping,
  stopShortcut,
  annotationColor = null,
  onPause,
  onResume,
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
        className={cn(
          "mr-2 ml-1 size-2.5 rounded-full",
          isPaused
            ? "bg-(--alerte)"
            : "bg-(--accent) [animation:pulse_2.4s_ease-in-out_infinite]",
        )}
      />
      {/* « REC » et « PAUSE » partagent la même case : la pilule garde la largeur du plus long. */}
      <span
        data-tauri-drag-region
        className="grid text-sm leading-none font-semibold tracking-[0.06em]"
      >
        <span
          data-tauri-drag-region
          aria-hidden={isPaused}
          className={cn(
            "col-start-1 row-start-1",
            isPaused ? "invisible" : "text-(--accent)",
          )}
        >
          REC
        </span>
        <span
          data-tauri-drag-region
          aria-hidden={!isPaused}
          className={cn(
            "col-start-1 row-start-1",
            isPaused ? "text-(--alerte)" : "invisible",
          )}
        >
          PAUSE
        </span>
      </span>
      <span
        data-tauri-drag-region
        role="timer"
        className="mr-3 ml-2 min-w-[5ch] font-mono text-base leading-none font-medium text-(--texte) tabular-nums"
      >
        <span className="sr-only">Durée enregistrée </span>
        {formatChrono(elapsedSeconds)}
      </span>
      <PillButton
        label={isPaused ? "Reprendre l'enregistrement" : "Mettre en pause"}
        onClick={isPaused ? onResume : onPause}
        className="mr-1"
      >
        {isPaused ? <ResumeGlyph /> : <PauseGlyph />}
      </PillButton>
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
      {annotationColor !== null && (
        // Élément non interactif jusqu'au choix de couleur depuis la barre ; liseré clair pour rester
        // lisible, même en blanc, sur le fond de la barre.
        <span
          data-tauri-drag-region
          title={`Couleur des annotations : ${annotationColor.label}`}
          role="img"
          aria-label={`Couleur des annotations : ${annotationColor.label}`}
          className="mx-1.5 inline-block size-4 shrink-0 rounded-full border border-(--texte-secondaire)"
          style={{ backgroundColor: annotationColor.hex }}
        />
      )}
      <PillButton
        label={`Arrêter l'enregistrement (${stopShortcut})`}
        onClick={onStop}
        disabled={isStopping}
        className="peer"
      >
        <span aria-hidden="true" className="size-3 rounded-[2px] bg-current" />
      </PillButton>
      {/* Infobulle : au survol ou au focus clavier de « Arrêter » seulement */}
      <span
        aria-hidden="true"
        className="absolute top-[calc(100%+var(--spacing)*3)] left-1/2 hidden w-max max-w-[calc(100vw-2rem)] -translate-x-1/2 flex-wrap items-center gap-2 rounded-(--rayon-controle) bg-(--surface-relevee) px-3 py-2 text-sm leading-[1.2] whitespace-normal text-(--texte) peer-hover:inline-flex peer-focus-visible:inline-flex [box-shadow:var(--ombre-flottante)]"
      >
        Arrêter l'enregistrement
        <kbd className="font-mono text-[0.8125rem] leading-none font-medium whitespace-nowrap text-(--texte-secondaire)">
          {stopShortcut}
        </kbd>
      </span>
    </div>
  );
}

function PauseGlyph() {
  return (
    <svg
      viewBox="0 0 24 24"
      width="14"
      height="14"
      fill="currentColor"
      aria-hidden="true"
    >
      <rect x="6" y="5" width="4" height="14" rx="1" />
      <rect x="14" y="5" width="4" height="14" rx="1" />
    </svg>
  );
}

function ResumeGlyph() {
  return (
    <svg
      viewBox="0 0 24 24"
      width="14"
      height="14"
      fill="currentColor"
      aria-hidden="true"
    >
      <path d="M8 5v14l11-7z" />
    </svg>
  );
}
