// La vue « Lire » du prompteur, côté conteneur : le moteur de lecture (horloge, vitesse en mots par
// minute, poids des mots), les touches, la molette, le compte à rebours, la position gardée et les
// commandes. Le rendu du texte est dans `prompter-reader`, celui des commandes dans `prompter-controls`.

import { useEffect, useMemo, useRef, useState } from "react";
import type { ShortcutAction } from "@/features/prompter/domain/keymap";
import { parse } from "@/features/prompter/domain/markdown-parse";
import type { Document } from "@/features/prompter/domain/markdown-types";
import { documentDuration } from "@/features/prompter/domain/playback-duration";
import {
  buildProgress,
  resumeWordProgress,
} from "@/features/prompter/domain/resume-point";
import { PrompterControls } from "@/features/prompter/ui/composites/prompter-controls";
import { PrompterReader } from "@/features/prompter/ui/composites/prompter-reader";
import { PrompterTitleBar } from "@/features/prompter/ui/composites/prompter-title-bar";
import { useElementHeight } from "@/features/prompter/ui/containers/use-element-height";
import { useEngine } from "@/features/prompter/ui/containers/use-engine";
import { useKeyboardShortcuts } from "@/features/prompter/ui/containers/use-keyboard-shortcuts";
import type { ProgressSource } from "@/features/prompter/ui/containers/use-prompter-document";
import {
  useGlobalRestart,
  useGlobalToggle,
} from "@/features/prompter/ui/containers/use-prompter-window";
import { useWheelOverride } from "@/features/prompter/ui/containers/use-wheel-override";
import type { PrompterProgress } from "@/shared/lib/prompter-api";
import {
  PROMPTER_RANGES,
  type PrompterPreferences,
} from "@/shared/lib/prompter-preferences-api";

/** Pixels de molette pour avancer d'un mot. */
const WHEEL_PIXELS_PER_WORD = 20;
/** Pause de la lecture avant de garder la position : le disque est lent. */
const PROGRESS_SAVE_EVERY_MS = 5000;

/** Index de la section qui contient ce token, ou -1 s'il n'en a aucune. */
function sectionIndexAt(doc: Document, tokenIndex: number): number {
  return doc.sections.findIndex(
    (section) =>
      tokenIndex >= section.tokenRange[0] && tokenIndex < section.tokenRange[1],
  );
}

type PrompterReadingProps = {
  text: string;
  /** La position gardée : la lecture reprend là. */
  progress: PrompterProgress;
  preferences: PrompterPreferences;
  onChangePreferences: (
    change: (current: PrompterPreferences) => PrompterPreferences,
  ) => void;
  onChangeProgress: (progress: PrompterProgress) => void;
  registerProgressSource: (source: ProgressSource | null) => void;
  /** Message d'échec d'enregistrement, visible même barre fermée. */
  problem: string | null;
  isControlsOpen: boolean;
  onChangeControlsOpen: (isOpen: boolean) => void;
  isFullscreen: boolean;
  onToggleFullscreen: () => void;
  onClose: () => void;
  onWrite: () => void;
};

export function PrompterReading({
  text,
  progress,
  preferences,
  onChangePreferences,
  onChangeProgress,
  registerProgressSource,
  problem,
  isControlsOpen,
  onChangeControlsOpen,
  isFullscreen,
  onToggleFullscreen,
  onClose,
  onWrite,
}: PrompterReadingProps) {
  const { appearance, playback } = preferences;
  const doc = useMemo(() => parse(text), [text]);
  // La reprise se décide une fois, à l'ouverture : le moteur naît à la position gardée.
  const [resume] = useState(() => ({
    wordProgress: resumeWordProgress(doc, progress),
  }));
  const engine = useEngine({ doc, wpm: playback.wpm, resume });
  const wheel = useWheelOverride({
    engine,
    pixelsPerWord: WHEEL_PIXELS_PER_WORD,
  });
  const [isCountingDown, setIsCountingDown] = useState(false);
  const zone = useRef<HTMLElement>(null);
  const availableHeight = useElementHeight(zone);

  // Les touches marchent sans bouton : la zone de lecture prend le focus à l'ouverture.
  useEffect(() => zone.current?.focus({ preventScroll: true }), []);

  useReadingProgress({
    doc,
    tokenIndex: engine.cursor.tokenIndex,
    isPlaying: engine.snapshot.state === "playing",
    onChangeProgress,
    registerProgressSource,
  });

  const updateAppearance = (
    patch: Partial<PrompterPreferences["appearance"]>,
  ) =>
    onChangePreferences((current) => ({
      ...current,
      appearance: { ...current.appearance, ...patch },
    }));
  const changeSpeed = (wpm: number) =>
    onChangePreferences((current) => ({
      ...current,
      playback: { ...current.playback, wpm },
    }));

  /** Lecture / pause ; le départ passe par le compte à rebours, et un texte fini repart du début. */
  const toggle = () => {
    if (engine.snapshot.state === "finished") engine.seekWord(0);
    if (engine.snapshot.state !== "playing" && playback.countdownSec > 0) {
      setIsCountingDown(true);
    } else {
      engine.toggle();
    }
  };

  const seekSection = (sectionId: string) => {
    if (doc.sections.some((section) => section.id === sectionId)) {
      engine.seekSection(sectionId);
      return;
    }
    // Sentinelles "+1" / "-1" émises par les touches page.
    const current = sectionIndexAt(doc, engine.cursor.tokenIndex);
    // Position n'appartenant à aucune section : sans ce garde, « section suivante » ramènerait au tout début.
    if (current < 0) return;
    const target = doc.sections[current + (sectionId === "+1" ? 1 : -1)];
    if (target) engine.seekSection(target.id);
  };

  const dispatch = (action: ShortcutAction) => {
    switch (action.kind) {
      case "toggle":
        return toggle();
      case "reset":
        return engine.seekWord(0);
      case "setSpeed":
        return changeSpeed(action.wpm);
      case "seekLine":
        return engine.seekToken(engine.cursor.tokenIndex + action.delta);
      case "seekSection":
        return seekSection(action.sectionId);
      case "toggleFullscreen":
        return onToggleFullscreen();
      case "toggleMirror":
        return updateAppearance({ mirror: !appearance.mirror });
    }
  };
  useKeyboardShortcuts(playback.wpm, dispatch);
  useGlobalToggle(true, toggle);
  useGlobalRestart(true, () => engine.seekWord(0));

  const durations = useMemo(
    () => documentDuration(doc, playback.wpm),
    [doc, playback.wpm],
  );
  const sectionIndex = sectionIndexAt(doc, engine.cursor.tokenIndex);
  const opacity = Math.max(
    PROMPTER_RANGES.windowOpacity.min,
    Math.min(1, appearance.windowOpacity),
  );

  return (
    <div className="relative h-full min-h-0">
      {/* L'opacité de la fenêtre atténue le titre et le texte ; la barre de commandes et les messages
          restent hors de cet élément, donc pleinement opaques. */}
      <div
        data-role="dimmed"
        style={{ opacity }}
        className={`flex h-full flex-col overflow-hidden ${
          isFullscreen ? "" : "rounded-(--rayon-carte) border border-(--filet)"
        }`}
      >
        {!isFullscreen && <PrompterTitleBar onClose={onClose} />}
        <PrompterReader
          doc={doc}
          appearance={appearance}
          playback={playback}
          cursor={engine.cursor}
          availableHeight={availableHeight}
          isCountingDown={isCountingDown}
          onCountdownDone={() => {
            setIsCountingDown(false);
            engine.play();
          }}
          onWheel={wheel.onWheel}
          zoneRef={zone}
        />
      </div>
      {problem && (
        <p
          role="alert"
          className={`absolute inset-x-2 z-30 rounded-(--rayon-controle) bg-(--erreur-fond) px-2 py-1 text-xs text-(--texte) ${
            // Sous la barre de titre (44 px), ou tout en haut en plein écran : jamais sous la barre de commandes.
            isFullscreen ? "top-2" : "top-12"
          }`}
        >
          {problem}
        </p>
      )}
      <PrompterControls
        isOpen={isControlsOpen}
        onToggleOpen={(byPointer) => {
          onChangeControlsOpen(!isControlsOpen);
          if (byPointer) zone.current?.focus({ preventScroll: true });
        }}
        isPlaying={engine.snapshot.state === "playing"}
        wpm={playback.wpm}
        fontSize={appearance.fontSize}
        elapsedMs={engine.snapshot.elapsedMs}
        totalMs={durations.totalMs}
        remainingMs={engine.snapshot.remainingMsAtCurrentSpeed}
        sections={durations.sections}
        currentSectionId={doc.sections[sectionIndex]?.id ?? null}
        isFullscreen={isFullscreen}
        onToggle={toggle}
        onRestart={() => engine.seekWord(0)}
        onChangeSpeed={changeSpeed}
        onChangeFontSize={(fontSize) => updateAppearance({ fontSize })}
        onSeekSection={seekSection}
        onToggleFullscreen={onToggleFullscreen}
        onWrite={onWrite}
        onReturnFocus={() => zone.current?.focus({ preventScroll: true })}
      />
    </div>
  );
}

type ReadingProgressOptions = {
  doc: Document;
  tokenIndex: number;
  isPlaying: boolean;
  onChangeProgress: (progress: PrompterProgress) => void;
  registerProgressSource: (source: ProgressSource | null) => void;
};

/**
 * Garde la position de lecture : au plus toutes les 5 s pendant la lecture, à la pause, et à la sortie
 * de la vue. Une fermeture de la fenêtre relit la position du moment par `registerProgressSource`.
 */
function useReadingProgress({
  doc,
  tokenIndex,
  isPlaying,
  onChangeProgress,
  registerProgressSource,
}: ReadingProgressOptions) {
  // Position vivante : lue par les minuteries sans les refaire à chaque image.
  const current = useRef({ doc, tokenIndex });
  current.current = { doc, tokenIndex };
  const save = useRef(onChangeProgress);
  save.current = onChangeProgress;

  useEffect(() => {
    const read = () =>
      buildProgress(current.current.doc, current.current.tokenIndex);
    registerProgressSource(read);
    return () => {
      save.current(read());
      registerProgressSource(null);
    };
  }, [registerProgressSource]);

  useEffect(() => {
    if (!isPlaying) return;
    const read = () =>
      buildProgress(current.current.doc, current.current.tokenIndex);
    const timer = setInterval(
      () => save.current(read()),
      PROGRESS_SAVE_EVERY_MS,
    );
    return () => {
      clearInterval(timer);
      // La lecture s'arrête (pause, fin, sortie) : la position est gardée.
      save.current(read());
    };
  }, [isPlaying]);
}
