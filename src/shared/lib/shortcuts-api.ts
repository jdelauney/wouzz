import { invoke } from "@tauri-apps/api/core";

// Les raccourcis de la rubrique « Raccourcis » (US-018) : lus, capturés et attribués par le cœur Rust.
// Même passage que `settings-api.ts`, pour garder chaque fichier sous les 300 lignes.

/** Les actions de Wouzz qui ont un raccourci (`ShortcutAction` côté Rust). */
export type ShortcutActionId =
  | "record"
  | "spotlight"
  | "zoom"
  | "annotate"
  | "bubble_top_left"
  | "bubble_top_right"
  | "bubble_bottom_left"
  | "bubble_bottom_right"
  | "bubble_fullscreen"
  | "bubble_toggle"
  | "prompter_play_pause"
  | "prompter_restart";

/** Une ligne de la rubrique « Raccourcis » : l'action, son nom, son raccourci écrit en clair (« Ctrl + Maj + G »). */
export type ShortcutRow = {
  action: ShortcutActionId;
  title: string;
  label: string;
  isDefault: boolean;
};

/** Ce que la page envoie : les modificateurs pressés et le code de touche virtuel. Le cœur contrôle tout. */
export type ShortcutKeys = {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  win: boolean;
  key: number;
};

/** Les actions et leur raccourci, à l'ouverture de la rubrique. */
export function fetchShortcuts(): Promise<ShortcutRow[]> {
  return invoke<ShortcutRow[]>("shortcuts_view");
}

/** Début d'une capture : le cœur retire les raccourcis de Wouzz, pour qu'aucun ne se déclenche. */
export function beginShortcutCapture(): Promise<void> {
  return invoke<void>("begin_shortcut_capture");
}

/** Fin d'une capture sans attribution (Échap, perte du focus) : le cœur repose les raccourcis. */
export function endShortcutCapture(): Promise<void> {
  return invoke<void>("end_shortcut_capture");
}

/**
 * Attribue le raccourci pressé à l'action. Rend la liste à jour, ou refuse avec un message en clair (touche non
 * permise, déjà pris par Wouzz ou par une autre application) : l'ancien raccourci est alors gardé.
 */
export function assignShortcut(
  action: ShortcutActionId,
  shortcut: ShortcutKeys,
): Promise<ShortcutRow[]> {
  return invoke<ShortcutRow[]>("assign_shortcut", { action, shortcut });
}

/**
 * « Rétablir » : ramène le raccourci d'origine de l'action. Rend la liste à jour, ou refuse avec un message en
 * clair (l'origine est prise par une autre action ou une autre application) : le raccourci actuel est gardé.
 */
export function restoreShortcut(
  action: ShortcutActionId,
): Promise<ShortcutRow[]> {
  return invoke<ShortcutRow[]>("restore_shortcut", { action });
}

/** Le raccourci en vigueur d'une action, écrit en clair : lu par toute fenêtre de Wouzz (barre, accueil). */
export function fetchShortcutLabel(action: ShortcutActionId): Promise<string> {
  return invoke<string>("shortcut_label", { action });
}
