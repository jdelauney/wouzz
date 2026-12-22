import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Les appels d'export de la fenêtre de fin vers le cœur Rust. La page ne donne jamais de chemin : le
// cœur connaît la vidéo, et reconnaît la fenêtre à son nom (voir `export_commands.rs`).

const EXPORT_PROGRESS_EVENT = "export-progress";

/**
 * « Exporter… » : le cœur écrit `<nom> (YouTube).mp4` à côté de la vidéo. Rend le nom du fichier créé,
 * ou `null` si le créateur a annulé ; échoue avec un message lisible par le créateur.
 */
export function exportFinishedVideo(): Promise<string | null> {
  return invoke<string | null>("export_finished_video");
}

/** Écoute l'avancement de l'export (0 à 99), sur cette fenêtre seulement. */
export function listenExportProgress(
  onChange: (percent: number) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<number>(
    EXPORT_PROGRESS_EVENT,
    (event) => onChange(event.payload),
  );
}

/** « Annuler » : le cœur arrête l'export et efface le fichier de travail ; la vidéo reste intacte. */
export function cancelExport(): Promise<void> {
  return invoke<void>("cancel_export");
}

/** « Ouvrir » la vidéo exportée depuis cette fenêtre, dans le lecteur par défaut. */
export function openExportedVideo(): Promise<void> {
  return invoke<void>("open_exported_video");
}
