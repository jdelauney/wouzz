import { estimateMs } from "@/features/prompter/domain/playback-duration";

export type EngineState = "idle" | "playing" | "paused" | "finished";

export type Snapshot = {
  /** Poids consommé depuis le début du document. */
  wordProgress: number;
  /** Temps de lecture réellement écoulé, pauses exclues. */
  elapsedMs: number;
  /** Estimation du temps restant à la vitesse courante. */
  remainingMsAtCurrentSpeed: number;
  state: EngineState;
};

export type Engine = {
  play(): void;
  pause(): void;
  toggle(): void;
  seek(wordProgress: number): void;
  setSpeed(wpm: number): void;
  snapshot(): Snapshot;
  getWpm(): number;
};

export type EngineOptions = {
  totalWeight: number;
  wpm: number;
  now: () => number;
  /**
   * Position de départ, en poids. Naître déjà placé est le seul moyen de
   * reprendre une lecture : un `seek` fait après coup frapperait le moteur du
   * document précédent, celui qu'on est justement en train de remplacer.
   * N'engage pas la lecture — l'état reste « idle » tant que rien n'a démarré.
   */
  initialProgress?: number;
};

export function createEngine({
  totalWeight,
  wpm,
  now,
  initialProgress = 0,
}: EngineOptions): Engine {
  let speed = wpm;
  /** Progression figée au dernier changement d'état. */
  let baseProgress = Math.max(0, Math.min(initialProgress, totalWeight));
  /** Temps de lecture accumulé au dernier changement d'état. */
  let baseElapsed = 0;
  /** Instant du dernier passage en lecture, null si à l'arrêt. */
  let startedAt: number | null = null;
  /** Faux tant qu'aucune lecture ni aucun saut n'a eu lieu. */
  let started = false;

  const clamp = (p: number) => Math.max(0, Math.min(p, totalWeight));

  function currentProgress(): number {
    if (startedAt === null) return baseProgress;
    return clamp(baseProgress + ((now() - startedAt) * speed) / 60_000);
  }

  function currentElapsed(): number {
    if (startedAt === null) return baseElapsed;
    return baseElapsed + (now() - startedAt);
  }

  /** Fige l'état courant dans les bases et arrête l'horloge. */
  function freeze(): void {
    baseProgress = currentProgress();
    baseElapsed = currentElapsed();
    startedAt = null;
  }

  function state(): EngineState {
    if (started && currentProgress() >= totalWeight) return "finished";
    if (startedAt !== null) return "playing";
    return started ? "paused" : "idle";
  }

  const engine: Engine = {
    play() {
      if (startedAt !== null) return;
      if (baseProgress >= totalWeight) return;
      started = true;
      startedAt = now();
    },

    pause() {
      if (startedAt === null) return;
      freeze();
    },

    toggle() {
      if (startedAt === null) engine.play();
      else engine.pause();
    },

    seek(wordProgress: number) {
      // Repositionner le texte en cours de lecture est une correction, pas un
      // arrêt : le défilement reprend tout seul. On teste `state()` et non
      // `startedAt`, pour qu'un saut arrière depuis la fin reste en pause.
      const wasPlaying = state() === "playing";
      freeze();
      baseProgress = clamp(wordProgress);
      started = true;
      if (wasPlaying) startedAt = now();
    },

    setSpeed(next: number) {
      const wasPlaying = startedAt !== null;
      freeze();
      speed = next;
      if (wasPlaying) startedAt = now();
    },

    getWpm() {
      return speed;
    },

    snapshot(): Snapshot {
      const progress = currentProgress();
      return {
        wordProgress: progress,
        elapsedMs: currentElapsed(),
        remainingMsAtCurrentSpeed: estimateMs(totalWeight - progress, speed),
        state: state(),
      };
    },
  };

  return engine;
}
