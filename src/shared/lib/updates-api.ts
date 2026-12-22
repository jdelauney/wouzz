import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre les pages et les mises à jour du cœur Rust. Le cœur vérifie lui-même
// la fenêtre appelante, et construit seul l'adresse de la page de téléchargement.

// Nom de l'événement envoyé après une vérification (voir `update_commands.rs`).
const UPDATE_STATE_EVENT = "update-state";

/** La version installée et le résultat de la dernière vérification (`idle` : rien à dire). */
export type UpdateState = { installed: string } & (
  | { status: "idle" | "checking" | "upToDate" | "failed" }
  | { status: "available"; version: string }
);

/** Écoute le résultat des vérifications ; renvoie la fonction qui arrête l'écoute. */
export function listenUpdateState(
  onChange: (state: UpdateState) => void,
): Promise<() => void> {
  return listen<UpdateState>(UPDATE_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** La version plus récente publiée (« 0.3.0 »), ou `null` s'il n'y a rien à annoncer. */
export function fetchAvailableUpdate(): Promise<string | null> {
  return invoke<string | null>("available_update");
}

/** La version à annoncer après chaque vérification, `null` s'il n'y en a pas. */
export function listenAvailableUpdate(
  onChange: (version: string | null) => void,
): Promise<() => void> {
  return listenUpdateState((state) =>
    onChange(state.status === "available" ? state.version : null),
  );
}

/** La version installée et le dernier résultat connu (réservé aux Réglages). */
export function fetchUpdateState(): Promise<UpdateState> {
  return invoke<UpdateState>("update_state");
}

/** Demande une vérification (réservé aux Réglages). `checking` : une autre est déjà en cours. */
export function checkForUpdates(): Promise<UpdateState> {
  return invoke<UpdateState>("check_for_updates");
}

/** Ouvre la page de téléchargement de la version annoncée, dans le navigateur. */
export function openUpdatePage(): Promise<void> {
  return invoke<void>("open_update_page");
}

/** « Vérifier les mises à jour au lancement » : le choix gardé. */
export function fetchStartupCheck(): Promise<boolean> {
  return invoke<boolean>("startup_check_choice");
}

/** Garde ce choix ; refusé avec un message si le fichier ne peut pas être écrit. */
export function chooseStartupCheck(isEnabled: boolean): Promise<void> {
  return invoke<void>("choose_startup_check", { isEnabled });
}
