import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre les pages et les mises à jour du cœur Rust. Le cœur vérifie lui-même
// la fenêtre appelante, et construit seul l'adresse de la page de téléchargement.

// Nom de l'événement envoyé après une vérification (voir `update_commands.rs`).
const UPDATE_NOTICE_EVENT = "update-notice";

/** La version plus récente publiée (« 0.3.0 »), ou `null` s'il n'y a rien à annoncer. */
export function fetchAvailableUpdate(): Promise<string | null> {
  return invoke<string | null>("available_update");
}

/** Écoute le résultat des vérifications ; renvoie la fonction qui arrête l'écoute. */
export function listenAvailableUpdate(
  onChange: (version: string | null) => void,
): Promise<() => void> {
  return listen<string | null>(UPDATE_NOTICE_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** Ouvre la page de téléchargement de la version annoncée, dans le navigateur. */
export function openUpdatePage(): Promise<void> {
  return invoke<void>("open_update_page");
}
