// Le moteur du défilement du prompteur : une avancée de 0 (début du texte à la ligne de lecture) à 1
// (fin du texte à la ligne de lecture), à vitesse constante. Durée totale = nombre de mots / vitesse
// choisie, donc la vitesse moyenne vaut la vitesse en mots par minute. Sans horloge ni écran : le
// temps écoulé lui est donné, ce qui le rend testable.

const MS_PER_MINUTE = 60_000;
/** Une image trop tardive (fenêtre figée ou cachée) ne fait pas sauter le texte. */
export const MAX_FRAME_MS = 100;

/** Le nombre de mots : suites de caractères séparées par des espaces ou des sauts de ligne. */
export function countWords(text: string): number {
  return text.split(/\s+/).filter((word) => word !== "").length;
}

export class ScrollPlayback {
  private currentProgress = 0;
  private playing = false;

  constructor(
    private wordCount: number,
    private speedWpm: number,
  ) {}

  get progress(): number {
    return this.currentProgress;
  }

  get isPlaying(): boolean {
    return this.playing;
  }

  get isFinished(): boolean {
    return this.currentProgress >= 1;
  }

  get speed(): number {
    return this.speedWpm;
  }

  /** Changer la vitesse ou le texte garde l'avancée déjà faite : le texte ne saute pas. */
  setSpeed(speedWpm: number): void {
    this.speedWpm = speedWpm;
  }

  setWordCount(wordCount: number): void {
    this.wordCount = wordCount;
  }

  play(): void {
    this.playing = !this.isFinished;
  }

  pause(): void {
    this.playing = false;
  }

  /** Retour au début, en pause. */
  restart(): void {
    this.currentProgress = 0;
    this.playing = false;
  }

  /** Lecture / pause ; à la fin du texte, repart du début. */
  toggle(): void {
    if (this.isFinished) {
      this.restart();
      this.play();
      return;
    }
    this.playing = !this.playing;
  }

  /** Fait avancer de `elapsedMs` (plafonné) si la lecture est en cours ; s'arrête à la fin. */
  advance(elapsedMs: number): void {
    if (!this.playing) return;
    const elapsed = Math.min(Math.max(elapsedMs, 0), MAX_FRAME_MS);
    const progressPerMs =
      this.speedWpm / (Math.max(this.wordCount, 1) * MS_PER_MINUTE);
    this.currentProgress = Math.min(
      1,
      this.currentProgress + elapsed * progressPerMs,
    );
    if (this.isFinished) this.playing = false;
  }
}
