import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Seul point de passage entre la fenêtre de fin d'enregistrement et le cœur Rust : les composants
// n'appellent jamais `invoke` ni `listen` directement. La fenêtre ne donne jamais de chemin : le
// cœur connaît la vidéo qu'il vient de créer, et reconnaît la fenêtre à son nom.

/** Début du nom des fenêtres de fin (`finish-1`, `finish-2`…), une par vidéo : voir `finish_window.rs`. */
export const FINISH_WINDOW_PREFIX = "finish-";

/** Où en est la vidéo : son fichier se finalise, elle est prête, ou elle a disparu du dossier. */
export type FinishedVideoState = "finalizing" | "ready" | "missing";

/** Ce que la fenêtre affiche d'une vidéo (voir `VideoView` dans `finish.rs`). */
export interface FinishedVideo {
  /** Le nom sans extension (`2026-12-06 14-32`). */
  name: string;
  /** Le nom avec l'extension (`2026-12-06 14-32.mp4`). */
  fileName: string;
  /** La durée lisible (« 4 min 12 s »). */
  duration: string;
  state: FinishedVideoState;
}

/**
 * Où en sont les sous-titres de la vidéo (voir `CaptionStatus` dans `captions/jobs.rs`).
 */
export type CaptionStatus =
  | { kind: "transcribing"; percent: number }
  | { kind: "created" }
  | { kind: "cancelled" }
  | { kind: "no-speech" }
  | { kind: "failed" }
  | { kind: "write-failed" };

// Noms des événements envoyés par le cœur (voir `finish_window.rs`) : fichier fermé, sous-titres.
const VIDEO_READY_EVENT = "video-ready";
const CAPTIONS_EVENT = "captions-changed";
const SUBTITLED_PROGRESS_EVENT = "subtitled-progress";

/** La vidéo de cette fenêtre ; `null` si le cœur ne la connaît pas (fenêtre ouverte à tort). */
export function fetchFinishedVideo(): Promise<FinishedVideo | null> {
  return invoke<FinishedVideo | null>("finish_video");
}

/**
 * Écoute « la vidéo est prête », sur cette fenêtre seulement : l'événement d'une autre fenêtre de
 * fin ne la concerne pas. Renvoie la fonction qui arrête l'écoute.
 */
export function listenVideoReady(onReady: () => void): Promise<() => void> {
  return getCurrentWebviewWindow().listen<number>(VIDEO_READY_EVENT, () =>
    onReady(),
  );
}

/** L'état des sous-titres de la vidéo ; `null` si la case « Sous-titres » n'était pas cochée. */
export function fetchCaptionStatus(): Promise<CaptionStatus | null> {
  return invoke<CaptionStatus | null>("finish_captions");
}

/** Écoute les changements d'état des sous-titres, sur cette fenêtre seulement. */
export function listenCaptionStatus(
  onChange: (status: CaptionStatus) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<CaptionStatus>(
    CAPTIONS_EVENT,
    (event) => onChange(event.payload),
  );
}

/** « Annuler » la transcription : le cœur l'arrête, aucun `.srt`, la vidéo reste intacte. */
export function cancelCaptions(): Promise<void> {
  return invoke<void>("cancel_captions");
}

/**
 * « Créer une version sous-titrée » : le cœur écrit `<nom> (sous-titres).mp4` à côté de la vidéo. La
 * promesse se termine quand le fichier existe (`true`) ; elle rend `false` quand rien n'est créé parce
 * que le créateur a refusé de générer les sous-titres d'abord, ou que la transcription n'a rien donné
 * (l'état des sous-titres dit déjà pourquoi) ; elle échoue avec un message lisible par le créateur.
 */
export function createSubtitledVideo(): Promise<boolean> {
  return invoke<boolean>("create_subtitled_video");
}

/** Écoute l'avancement de la création de la version sous-titrée (0 à 100), sur cette fenêtre seulement. */
export function listenSubtitledProgress(
  onChange: (percent: number) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<number>(
    SUBTITLED_PROGRESS_EVENT,
    (event) => onChange(event.payload),
  );
}

/** « Annuler » la création : le cœur l'arrête et efface le fichier de travail ; la vidéo reste intacte. */
export function cancelSubtitledVideo(): Promise<void> {
  return invoke<void>("cancel_subtitled_video");
}

/** « Ouvrir » la version sous-titrée créée depuis cette fenêtre, dans le lecteur par défaut. */
export function openSubtitledVideo(): Promise<void> {
  return invoke<void>("open_subtitled_video");
}

/** « Ouvrir » : lecteur par défaut de Windows. Échoue avec un message lisible par le créateur. */
export function openFinishedVideo(): Promise<void> {
  return invoke<void>("open_finished_video");
}

/** « Afficher dans le dossier » : l'Explorateur, la vidéo sélectionnée. */
export function revealFinishedVideo(): Promise<void> {
  return invoke<void>("reveal_finished_video");
}

/**
 * « Renommer » : `name` est le nom tapé, sans extension. Le cœur revérifie le nom, construit lui-même
 * le fichier visé et rend la vidéo à jour ; il refuse (message en français) un nom vide, interdit,
 * réservé ou déjà pris, et la vidéo garde alors son ancien nom.
 */
export function renameFinishedVideo(name: string): Promise<FinishedVideo> {
  return invoke<FinishedVideo>("rename_finished_video", { name });
}

/** « Ouvrir le dossier Vidéos\Wouzz » : ce qui reste quand la vidéo a disparu. */
export function openVideosFolder(): Promise<void> {
  return invoke<void>("open_videos_folder");
}

/** Ferme cette fenêtre de fin ; la vidéo reste dans son dossier. */
export function closeFinish(): Promise<void> {
  return invoke<void>("close_finish");
}

/**
 * La fenêtre épouse sa carte : `height` est la hauteur de la carte en pixels CSS. Le cœur la borne à
 * l'écran ; la largeur ne change pas.
 */
export function fitFinishWindow(height: number): Promise<void> {
  return invoke<void>("fit_finish_window", { height });
}
