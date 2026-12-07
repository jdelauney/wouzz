import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre la fenêtre « settings » (les Réglages des effets) et le cœur Rust. Le
// cœur vérifie lui-même que chaque appel vient de cette fenêtre.

/** Ce que les Réglages savent de Wouzz : seulement si un enregistrement est en cours. */
export type SettingsState = { isRecording: boolean };

// Nom de l'événement envoyé par le cœur à chaque changement d'état de l'enregistrement.
const SETTINGS_STATE_EVENT = "settings-state";

/** L'état actuel ; `null` si le cœur ne répond pas comme prévu. */
export function fetchSettingsState(): Promise<SettingsState | null> {
  return invoke<SettingsState | null>("settings_state");
}

/** Écoute les changements d'état ; renvoie la fonction qui arrête l'écoute. */
export function listenSettingsState(
  onChange: (state: SettingsState) => void,
): Promise<() => void> {
  return listen<SettingsState>(SETTINGS_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** La croix et Échap : le cœur ferme la fenêtre ; les valeurs déjà réglées restent. */
export function closeSettings(): Promise<void> {
  return invoke<void>("close_settings");
}
