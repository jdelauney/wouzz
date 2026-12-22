import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Les appels d'export vers le cœur Rust, depuis la fenêtre de fin et la fenêtre du choix. La page ne
// donne jamais de chemin : le cœur connaît la vidéo, et reconnaît chaque fenêtre à son nom (voir
// `export_commands.rs` et `export_window.rs`).

const EXPORT_PROGRESS_EVENT = "export-progress";
const EXPORT_TOOL_STATE_EVENT = "export-tool-state";
const EXPORT_CLOSE_REQUESTED_EVENT = "export-close-requested";
const EXPORT_LIMIT_CHECK_EVENT = "export-limit-check";

/** Ce que « Exporter… » a donné : choix refermé, export annulé, ou fichier créé. */
export type ExportOutcome =
  | { kind: "dismissed" }
  | { kind: "cancelled" }
  | { kind: "exported"; fileName: string; weight: ExportWeight | null };

/** Le poids de l'export et celui de la vidéo exportée, en octets. */
export interface ExportWeight {
  exportedBytes: number;
  sourceBytes: number;
}

/** L'avancement d'un export (0 à 99) et le nom de son profil. */
export interface ExportProgress {
  profile: string;
  percent: number;
}

/** Ce qui se règle dans un profil, en valeurs d'une liste fermée. */
export interface ProfileSettings {
  definition: "original" | "1080p" | "720p";
  /** De 0 (« plus léger ») à 7 (« plus net »). */
  quality: number;
  sound: "light" | "normal" | "high";
  /** La limite de poids en Mo, qui remplace la qualité de l'image. */
  max_megabytes?: number;
}

/** Le profil fourni « Taille maximale », dont la limite se saisit à chaque export. */
export const MAX_SIZE_PROFILE_ID = "max-size";

export interface ExportProfile {
  id: string;
  label: string;
  usage: string;
  effect: string;
  isPersonal: boolean;
  settings: ProfileSettings;
}

/** La liste après un changement, et l'identifiant du profil à sélectionner à la place du changé. */
export interface SavedProfiles {
  profiles: ExportProfile[];
  selected: string;
}

/** La vidéo d'origine, ou sa version sous-titrée. */
export type ExportSource = "original" | "subtitled";

/** Ce que la fenêtre du choix affiche. */
export interface ExportChoiceState {
  profiles: ExportProfile[];
  /** L'identifiant du profil présélectionné (le dernier utilisé). */
  selected: string;
  hasSubtitled: boolean;
  /** La dernière limite de « Taille maximale », en Mo ; absente avant le premier export limité. */
  lastLimit?: number;
  /** L'étape de l'outil d'export, sinon `null` : la fenêtre propose les profils. */
  tool: ExportToolState | null;
}

/** Pourquoi l'outil d'export n'a pas pu être installé. */
export type ExportToolProblem =
  | "offline"
  | "interrupted"
  | "unavailable"
  | "corrupted"
  | "disk"
  | "install";

/** Le téléchargement de l'outil d'export, quand le PC n'en a aucun d'utilisable. */
export interface ExportToolState {
  phase: "announce" | "downloading" | "installing" | "failed";
  percent: number;
  problem: ExportToolProblem | null;
  sizeMegabytes: number;
}

/** Après « Exporter » avec une limite de poids : la vidéo est lue, puis la limite parfois refusée. */
export type ExportLimitCheck =
  | { kind: "checking" }
  | { kind: "refused"; message: string };

export interface ExportChoice {
  profile: string;
  source: ExportSource;
  /** Les réglages ajustés pour cet export seulement. */
  settings?: ProfileSettings;
}

/** « Enregistrer ce profil » : `profile` est celui qu'on a personnalisé. Échoue avec un message lisible. */
export function saveExportProfile(request: {
  profile: string;
  name: string;
  settings: ProfileSettings;
}): Promise<SavedProfiles> {
  return invoke<SavedProfiles>("save_export_profile", { request });
}

/** « Mettre à jour » : le profil personnel prend ces réglages. */
export function updateExportProfile(request: {
  profile: string;
  settings: ProfileSettings;
}): Promise<SavedProfiles> {
  return invoke<SavedProfiles>("update_export_profile", { request });
}

/** Renomme un profil personnel ; `selected` est son nouvel identifiant. */
export function renameExportProfile(request: {
  profile: string;
  name: string;
}): Promise<SavedProfiles> {
  return invoke<SavedProfiles>("rename_export_profile", { request });
}

/** Supprime un profil personnel ; `selected` est « YouTube ». */
export function deleteExportProfile(profile: string): Promise<SavedProfiles> {
  return invoke<SavedProfiles>("delete_export_profile", { profile });
}

/**
 * « Exporter… » : le cœur ouvre le choix du profil, puis écrit `<nom> (<profil>).mp4` à côté de la
 * vidéo. Échoue avec un message lisible par le créateur.
 */
export function exportFinishedVideo(): Promise<ExportOutcome> {
  return invoke<ExportOutcome>("export_finished_video");
}

/** Écoute l'avancement de l'export, sur cette fenêtre seulement. */
export function listenExportProgress(
  onChange: (progress: ExportProgress) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<ExportProgress>(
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

/** Les profils à proposer ; `null` sans choix en cours. */
export function fetchExportChoice(): Promise<ExportChoiceState | null> {
  return invoke<ExportChoiceState | null>("export_choice_state");
}

/** « Exporter » (un choix) ou « Annuler » (`null`, ou Échap). */
export function answerExportChoice(choice: ExportChoice | null): Promise<void> {
  return invoke<void>("answer_export_choice", { choice });
}

/** Écoute les étapes du téléchargement de l'outil d'export, sur cette fenêtre seulement. */
export function listenExportToolState(
  onChange: (state: ExportToolState) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<ExportToolState>(
    EXPORT_TOOL_STATE_EVENT,
    (event) => onChange(event.payload),
  );
}

/** Écoute la vérification de la limite de poids, sur cette fenêtre seulement. */
export function listenExportLimitCheck(
  onChange: (check: ExportLimitCheck) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<ExportLimitCheck>(
    EXPORT_LIMIT_CHECK_EVENT,
    (event) => onChange(event.payload),
  );
}

/** « Télécharger » : rien ne part avant ce clic. « Annuler » passe par `answerExportChoice(null)`. */
export function startExportToolDownload(): Promise<void> {
  return invoke<void>("start_export_tool_download");
}

/** La page du code source de l'outil, ouverte dans le navigateur par le cœur (adresse fixe). */
export function openExportToolSources(): Promise<void> {
  return invoke<void>("open_export_tool_sources");
}

/**
 * Le créateur veut fermer la fenêtre de fin pendant un export (« Fermer », la croix, Échap ou
 * Alt + F4) : le cœur la garde ouverte et attend la réponse à la question.
 */
export async function listenExportCloseRequested(
  onRequest: () => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen(EXPORT_CLOSE_REQUESTED_EVENT, () =>
    onRequest(),
  );
}

/** « Annuler l'export et fermer » : le cœur arrête l'export, sans laisser de fichier, et ferme. */
export function closeFinishCancellingExport(): Promise<void> {
  return invoke<void>("cancel_export_and_close");
}
