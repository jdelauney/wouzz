import { invoke } from "@tauri-apps/api/core";

// Seul point de passage entre la fenêtre « panel » (le panneau de l'icône) et le cœur Rust. Le cœur
// vérifie lui-même que chaque appel vient de cette fenêtre.

/** Le nom du préréglage actif ; `null` si le cœur ne répond pas comme prévu. */
export function fetchPanelPreset(): Promise<string | null> {
  return invoke<string | null>("panel_preset");
}

/** Échap : ferme le panneau. */
export function closePanel(): Promise<void> {
  return invoke<void>("close_panel");
}

/** « Quitter Wouzz » : la vidéo en cours est finalisée avant de quitter. */
export function quitFromPanel(): Promise<void> {
  return invoke<void>("quit_from_panel");
}
