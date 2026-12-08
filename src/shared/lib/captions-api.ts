import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Seul point de passage entre l'éditeur des sous-titres (et le bouton « Corriger les sous-titres » de la
// fenêtre de fin) et le cœur Rust. La page ne donne jamais de chemin : le cœur connaît la vidéo, lit et
// écrit lui-même son `.srt`, et reconnaît la fenêtre à son nom.

/** Une phrase des sous-titres (voir `PhraseView` dans `editing_session.rs`). */
export interface CaptionPhrase {
  /** Début en millisecondes : pour sauter à cet instant de la vidéo. */
  startMs: number;
  /** L'heure de début lisible (« 01:24 »). */
  time: string;
  /** Le texte : une ou deux lignes séparées par un retour à la ligne. */
  text: string;
}

/** Ce que l'éditeur affiche à l'ouverture. */
export interface CaptionsEditorView {
  phrases: CaptionPhrase[];
  /** Le chemin de la vidéo, donné par le cœur (jamais choisi par la page) : voir `videoUrl`. */
  videoPath: string;
}

/** Pourquoi le cœur refuse le texte d'une phrase (voir `TextProblem::code`). */
export type TextProblemReason =
  | "too-many-lines"
  | "line-too-long"
  | "control-character";

/** Le texte refusé d'une phrase : son rang dans la liste, et la raison. */
export interface PhraseProblem {
  index: number;
  reason: TextProblemReason;
}

/**
 * Ce que donne « Enregistrer » : écrit (avec les phrases qui restent, les phrases vidées sont retirées),
 * textes refusés (rien n'est écrit), ou `.srt` impossible à remplacer (il est intact).
 */
export type SaveCaptionsOutcome =
  | { status: "saved"; phrases: CaptionPhrase[] }
  | { status: "invalid"; problems: PhraseProblem[] }
  | { status: "write-failed" };

// Nom de l'événement envoyé par le cœur (voir `captions_editor_window.rs`) : Alt + F4 sur la fenêtre.
const CLOSE_REQUESTED_EVENT = "captions-editor-close-requested";

/**
 * « Corriger les sous-titres », depuis la fenêtre de fin : le cœur lit le `.srt` de la vidéo de cette
 * fenêtre et ouvre l'éditeur. Échoue avec un message lisible par le créateur (`.srt` illisible…).
 */
export function openCaptionsEditor(): Promise<void> {
  return invoke<void>("open_captions_editor");
}

/** Les phrases à corriger ; `null` sans correction en cours. */
export function fetchCaptionsEditor(): Promise<CaptionsEditorView | null> {
  return invoke<CaptionsEditorView | null>("captions_editor_state");
}

/**
 * L'adresse du lecteur pour la vidéo du cœur : protocole `asset` de Tauri, dont la portée est ouverte
 * par le cœur pour ce seul fichier (une autre vidéo n'est pas lisible).
 */
export function videoUrl(videoPath: string): string {
  return convertFileSrc(videoPath);
}

/** « Enregistrer » : un texte par phrase, dans l'ordre ; le cœur revérifie chaque texte. */
export function saveCaptions(texts: string[]): Promise<SaveCaptionsOutcome> {
  return invoke<SaveCaptionsOutcome>("save_captions", { texts });
}

/** Ferme l'éditeur ; les corrections non enregistrées sont perdues (à décider avant). */
export function closeCaptionsEditor(): Promise<void> {
  return invoke<void>("close_captions_editor");
}

/**
 * Écoute la demande de fermeture venue d'ailleurs que des boutons (Alt + F4) : la fenêtre ne se ferme
 * pas seule, la page décide. Renvoie la fonction qui arrête l'écoute.
 */
export function listenCloseRequested(
  onRequested: () => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen(CLOSE_REQUESTED_EVENT, () =>
    onRequested(),
  );
}
