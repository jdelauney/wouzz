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
