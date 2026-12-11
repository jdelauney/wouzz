import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre les fenêtres de contrôle de l'enregistrement et le cœur Rust :
// les composants n'appellent jamais `invoke` ni `listen` directement.

// Nom de l'événement envoyé par le cœur quand la capture tourne (voir `control_windows.rs`).
const RECORDING_STARTED_EVENT = "recording-started";

/** Prévient le cœur que le contenu de la fenêtre est chargé : il peut la montrer. */
export function notifyWindowReady(): Promise<void> {
  return invoke<void>("window_ready");
}

/** Demande au cœur d'arrêter l'enregistrement en cours. */
export function requestStopRecording(): Promise<void> {
  return invoke<void>("stop_recording");
}

/**
 * Écoute le départ de la capture ; `onStarted` reçoit l'instant du départ (millisecondes depuis 1970).
 * Renvoie la fonction qui arrête l'écoute.
 */
export function listenRecordingStarted(
  onStarted: (startedAtMilliseconds: number) => void,
): Promise<() => void> {
  return listen<number>(RECORDING_STARTED_EVENT, (event) =>
    onStarted(event.payload),
  );
}

/** Demande au cœur de mettre l'enregistrement en pause. */
export function requestPauseRecording(): Promise<void> {
  return invoke<void>("pause_recording");
}

/** Demande au cœur de reprendre l'enregistrement en pause. */
export function requestResumeRecording(): Promise<void> {
  return invoke<void>("resume_recording");
}

// Nom de l'événement envoyé par le cœur quand l'enregistrement passe en pause ou reprend (voir
// `control_windows.rs`).
const PAUSE_STATE_EVENT = "pause-state";

/** Où en est la pause : le chrono se fige, ou repart, à la durée enregistrée. */
export interface PauseState {
  isPaused: boolean;
  /** Durée enregistrée à cet instant, pauses non comptées. */
  recordedMilliseconds: number;
}

/** Écoute la pause et la reprise. Renvoie la fonction qui arrête l'écoute. */
export function listenPauseState(
  onChange: (state: PauseState) => void,
): Promise<() => void> {
  return listen<PauseState>(PAUSE_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}

// Nom de l'événement envoyé par le cœur quand la vidéo gagne ou perd la voix : sa charge est vraie
// si elle porte la voix (voir `control_windows.rs`).
const VOICE_STATE_EVENT = "voice-state";

/**
 * Écoute l'état de la voix de la vidéo en cours ; `onChange` reçoit vrai si elle porte la voix.
 * Renvoie la fonction qui arrête l'écoute.
 */
export function listenVoiceState(
  onChange: (hasVoice: boolean) => void,
): Promise<() => void> {
  return listen<boolean>(VOICE_STATE_EVENT, (event) => onChange(event.payload));
}

// Nom de l'événement envoyé par le cœur quand la vidéo porte le son du PC : sa charge est vraie si
// elle le porte (voir `control_windows.rs`).
const SYSTEM_SOUND_STATE_EVENT = "system-sound-state";

/**
 * Écoute l'état du son du PC de la vidéo en cours ; `onChange` reçoit vrai si elle le porte.
 * Renvoie la fonction qui arrête l'écoute.
 */
export function listenSystemSoundState(
  onChange: (hasSystemSound: boolean) => void,
): Promise<() => void> {
  return listen<boolean>(SYSTEM_SOUND_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** Une couleur de la palette fixe : identifiant, nom en français et valeur affichable (`#rrggbb`). */
export interface AnnotationColor {
  id: string;
  label: string;
  hex: string;
}

/** La couleur courante des annotations et la palette fixe où choisir. */
export interface AnnotationColorChoice {
  current: AnnotationColor;
  palette: AnnotationColor[];
}

/** Demande au cœur la couleur courante des annotations et la palette (lecture seule, réservée à la barre et aux Réglages). */
export async function fetchAnnotationColor(): Promise<AnnotationColorChoice> {
  const view = await invoke<{ current: string; palette: AnnotationColor[] }>(
    "annotation_color_view",
  );
  const current = view.palette.find((color) => color.id === view.current);
  if (current === undefined)
    throw new Error("couleur des annotations inconnue");
  return { current, palette: view.palette };
}

/** Change la couleur des annotations (une pastille de la palette) ; le cœur refuse toute autre valeur. */
export function chooseAnnotationColor(colorId: string): Promise<void> {
  return invoke<void>("set_annotation_color", { color: colorId });
}

/** Quel avertissement du micro afficher : aucun micro branché, ou accès refusé par Windows. */
export type MicWarningKind = "no-microphone" | "access-denied";

/** Demande au cœur quel avertissement afficher ; `null` s'il n'y en a pas (fenêtre ouverte à tort). */
export function fetchMicWarningKind(): Promise<MicWarningKind | null> {
  return invoke<MicWarningKind | null>("mic_warning_kind");
}

/** Réponse du créateur : enregistrer sans voix, ou annuler (rien ne démarre). */
export function answerMicWarning(
  answer: "record-without-voice" | "cancel",
): Promise<void> {
  return invoke<void>("answer_mic_warning", { answer });
}

/** Ouvre la page du micro dans les paramètres de confidentialité de Windows ; rien ne démarre. */
export function openMicrophoneSettings(): Promise<void> {
  return invoke<void>("open_microphone_settings");
}
