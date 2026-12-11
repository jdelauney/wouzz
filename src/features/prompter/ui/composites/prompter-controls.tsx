// Les commandes de la vue « Lire » : par défaut, seule une petite icône « Commandes » se voit, dans un
// coin de la zone de lecture. Un clic (jamais le survol) ouvre ou ferme une barre compacte posée par-
// dessus le texte, sans changer sa mise en page : lecture / pause, début, vitesse, taille, section,
// temps, plein écran, « Écrire ».
// Rien ne se décide ici : chaque geste remonte par un rappel.

import {
  Maximize,
  Minimize,
  Pause,
  PenLine,
  Play,
  RotateCcw,
  Settings,
  X,
} from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { formatClock } from "@/features/prompter/domain/clock-format";
import { PROMPTER_RANGES } from "@/shared/lib/prompter-preferences-api";
import { Button } from "@/shared/ui/button";

export type SectionChoice = { id: string; title: string; ms: number };

type PrompterControlsProps = {
  isOpen: boolean;
  /** `byPointer` : l'ouverture vient d'un clic de souris (le focus retourne alors à la zone de lecture). */
  onToggleOpen: (byPointer: boolean) => void;
  isPlaying: boolean;
  wpm: number;
  fontSize: number;
  elapsedMs: number;
  totalMs: number;
  remainingMs: number;
  /** Les sections du texte ; la liste de choix n'apparaît que s'il y en a plusieurs. */
  sections: SectionChoice[];
  currentSectionId: string | null;
  isFullscreen: boolean;
  onToggle: () => void;
  onRestart: () => void;
  onChangeSpeed: (wpm: number) => void;
  onChangeFontSize: (fontSize: number) => void;
  onSeekSection: (sectionId: string) => void;
  onToggleFullscreen: () => void;
  onWrite: () => void;
  /** Rend le focus à la zone de lecture : Espace reste lecture / pause après un geste à la souris. */
  onReturnFocus: () => void;
};

const BAR_BUTTON = "cursor-pointer";

export function PrompterControls(props: PrompterControlsProps) {
  const barId = useId();
  const { isOpen, onToggleOpen, onReturnFocus } = props;
  // Le dernier geste dans la barre vient-il de la souris ? Seule la souris rend le focus à la lecture :
  // au clavier, le focus reste où il est.
  const byPointer = useRef(false);
  const giveBackFocus = () => {
    if (byPointer.current) onReturnFocus();
  };
  const icon = useRef<HTMLButtonElement>(null);
  const bar = useRef<HTMLDivElement>(null);
  // Où mettre le focus au prochain changement : le premier bouton de la barre (ouverte au clavier) ou
  // l'icône (fermée au clavier). `null` : fermée autrement (Échap, souris), le focus va à la lecture.
  const focusAfter = useRef<"first" | "icon" | null>(null);

  useEffect(() => {
    const target = focusAfter.current;
    focusAfter.current = null;
    if (isOpen) {
      if (target === "first") bar.current?.querySelector("button")?.focus();
    } else if (target === "icon") {
      icon.current?.focus();
    } else if (target === null && wasOpen.current) {
      onReturnFocus();
    }
    wasOpen.current = isOpen;
  }, [isOpen, onReturnFocus]);
  const wasOpen = useRef(false);

  return (
    <>
      {!isOpen && (
        <Button
          ref={icon}
          type="button"
          variant="outline"
          size="icon-sm"
          aria-label="Commandes"
          title="Commandes"
          aria-expanded={false}
          aria-controls={barId}
          onClick={(event) => {
            focusAfter.current = event.detail > 0 ? null : "first";
            onToggleOpen(event.detail > 0);
          }}
          className="pointer-events-auto absolute right-2 bottom-2 z-30 cursor-pointer border-(--filet) bg-(--surface)/70 text-(--texte-secondaire) hover:bg-(--surface)"
        >
          <Settings aria-hidden="true" />
        </Button>
      )}
      <div
        id={barId}
        ref={bar}
        role="toolbar"
        aria-label="Commandes de lecture"
        hidden={!isOpen}
        onPointerDown={() => {
          byPointer.current = true;
        }}
        onKeyDown={() => {
          byPointer.current = false;
        }}
        className="pointer-events-auto absolute inset-x-0 bottom-0 z-20 flex items-start gap-2 rounded-b-(--rayon-carte) border-t border-(--filet) bg-(--surface) p-2 text-xs text-(--texte) shadow-lg"
      >
        {isOpen && (
          <>
            <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1.5">
              <Bar {...props} giveBackFocus={giveBackFocus} />
            </div>
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              aria-label="Fermer les commandes"
              title="Fermer les commandes"
              aria-expanded
              aria-controls={barId}
              onClick={(event) => {
                focusAfter.current = event.detail > 0 ? null : "icon";
                onToggleOpen(event.detail > 0);
              }}
              className="shrink-0 cursor-pointer"
            >
              <X aria-hidden="true" />
            </Button>
          </>
        )}
      </div>
    </>
  );
}

type BarProps = PrompterControlsProps & { giveBackFocus: () => void };

function Bar({
  isPlaying,
  wpm,
  fontSize,
  elapsedMs,
  totalMs,
  remainingMs,
  sections,
  currentSectionId,
  isFullscreen,
  onToggle,
  onRestart,
  onChangeSpeed,
  onChangeFontSize,
  onSeekSection,
  onToggleFullscreen,
  onWrite,
  onReturnFocus,
  giveBackFocus,
}: BarProps) {
  const playLabel = isPlaying ? "Pause" : "Lecture";
  /** Un bouton : son geste, puis le focus à la lecture si c'était la souris. */
  const then = (gesture: () => void) => () => {
    gesture();
    giveBackFocus();
  };
  return (
    <>
      <div className="flex items-center gap-1">
        <Button
          type="button"
          size="sm"
          onClick={then(onToggle)}
          title={`${playLabel} (Espace)`}
          className={`${BAR_BUTTON} text-xs`}
        >
          {isPlaying ? (
            <Pause aria-hidden="true" />
          ) : (
            <Play aria-hidden="true" />
          )}
          {playLabel}
        </Button>
        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          aria-label="Début"
          title="Retour au début (Début)"
          onClick={then(onRestart)}
          className={BAR_BUTTON}
        >
          <RotateCcw aria-hidden="true" />
        </Button>
      </div>

      <label className="flex items-center gap-2">
        Vitesse
        <input
          type="range"
          min={PROMPTER_RANGES.wpm.min}
          max={PROMPTER_RANGES.wpm.max}
          // Pas de 1, comme dans « prompter » ; les flèches haut et bas du clavier gardent 5.
          step={1}
          onPointerUp={giveBackFocus}
          value={wpm}
          onChange={(event) => onChangeSpeed(Number(event.currentTarget.value))}
          title="Vitesse de lecture (flèches haut et bas)"
          className="w-28 accent-(--accent)"
        />
        <span className="w-20 tabular-nums">{wpm} mots/min</span>
      </label>

      <FontSizeField
        value={fontSize}
        onCommit={onChangeFontSize}
        onReturnFocus={onReturnFocus}
      />

      {sections.length > 1 && (
        <label className="flex items-center gap-2">
          Section
          <select
            value={currentSectionId ?? ""}
            onChange={(event) => {
              onSeekSection(event.currentTarget.value);
              giveBackFocus();
            }}
            title="Aller à une section (pages précédente et suivante)"
            className="h-7 max-w-40 rounded-(--rayon-controle) border border-(--filet) bg-(--surface) px-1.5 text-xs"
          >
            {/* Sans cette option, un navigateur afficherait la première section comme en cours. */}
            {currentSectionId === null && <option value="">Aucune</option>}
            {sections.map((section) => (
              <option key={section.id} value={section.id}>
                {section.title} — {formatClock(section.ms)}
              </option>
            ))}
          </select>
        </label>
      )}

      <p className="flex items-center gap-1.5 tabular-nums">
        <span title="Temps de lecture écoulé">{formatClock(elapsedMs)}</span>
        <span className="text-(--texte-secondaire)">/</span>
        <span title="Durée totale estimée">{formatClock(totalMs)}</span>
        <span
          className="text-(--texte-secondaire)"
          title="Temps restant estimé"
        >
          reste {formatClock(remainingMs)}
        </span>
      </p>

      <div className="ml-auto flex items-center gap-1">
        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          aria-label={isFullscreen ? "Quitter le plein écran" : "Plein écran"}
          title={
            isFullscreen ? "Quitter le plein écran (F11)" : "Plein écran (F11)"
          }
          onClick={then(onToggleFullscreen)}
          className={BAR_BUTTON}
        >
          {isFullscreen ? (
            <Minimize aria-hidden="true" />
          ) : (
            <Maximize aria-hidden="true" />
          )}
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={then(onWrite)}
          title="Revenir au texte"
          className={`${BAR_BUTTON} text-xs`}
        >
          <PenLine aria-hidden="true" />
          Écrire
        </Button>
      </div>
    </>
  );
}

type FontSizeFieldProps = {
  value: number;
  onCommit: (fontSize: number) => void;
  onReturnFocus: () => void;
};

/** La taille en px, modifiable au clavier : la saisie reste libre jusqu'à Entrée ou la sortie du champ. */
function FontSizeField({ value, onCommit, onReturnFocus }: FontSizeFieldProps) {
  const { min, max } = PROMPTER_RANGES.fontSize;
  // `null` : pas de saisie en cours, le champ montre la valeur réelle.
  const [draft, setDraft] = useState<string | null>(null);

  const commit = () => {
    if (draft === null) return;
    const typed = Number.parseInt(draft, 10);
    if (Number.isFinite(typed)) {
      const next = Math.max(min, Math.min(max, typed));
      if (next !== value) onCommit(next);
    }
    setDraft(null);
  };

  return (
    <label className="flex items-center gap-1.5">
      Taille
      <input
        type="number"
        inputMode="numeric"
        min={min}
        max={max}
        step={PROMPTER_RANGES.fontSize.step}
        value={draft ?? String(value)}
        onChange={(event) => setDraft(event.currentTarget.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            commit();
            onReturnFocus();
          }
        }}
        title={`Taille du texte, de ${min} à ${max} px`}
        className="h-7 w-16 rounded-(--rayon-controle) border border-(--filet) bg-(--surface) px-1.5 text-xs tabular-nums"
      />
      px
    </label>
  );
}
