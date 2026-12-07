import { invoke } from "@tauri-apps/api/core";

// Seul point de passage entre la fenêtre « captions-prompt » et le cœur Rust. Le cœur vérifie lui-même
// que l'appel vient de cette fenêtre ; la page n'envoie jamais de chemin ni de nom de fichier.

/** Ce que le cœur dit à la fenêtre : le son du PC a-t-il été enregistré avec la vidéo ? */
export interface CaptionsPromptState {
  hasPcSound: boolean;
}

/** L'état à afficher ; `null` sans fenêtre en cours. */
export function fetchCaptionsPromptState(): Promise<CaptionsPromptState | null> {
  return invoke<CaptionsPromptState | null>("captions_prompt_state");
}

/** « Générer les sous-titres » (`true`) ou « Annuler » (`false`, ou Échap). */
export function answerCaptionsPrompt(generate: boolean): Promise<void> {
  return invoke<void>("answer_captions_prompt", { generate });
}
