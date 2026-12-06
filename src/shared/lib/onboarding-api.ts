import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre la fenêtre d'accueil et le cœur Rust : les composants n'appellent
// jamais `invoke` ni `listen` directement. Le cœur vérifie lui-même que l'appel vient de la fenêtre « onboarding ».

/** Prévient le cœur que l'accueil est affiché : il montre la fenêtre (elle était cachée, protégée de la capture). */
export function notifyOnboardingReady(): Promise<void> {
  return invoke<void>("onboarding_ready");
}

/** « Terminer » : le cœur mémorise l'accueil, allume les effets, montre l'icône près de l'horloge et ferme la fenêtre. */
export function finishOnboarding(): Promise<void> {
  return invoke<void>("finish_onboarding");
}

/** La croix de la barre de titre : le cœur ferme l'accueil, donc Wouzz (l'accueil reviendra au lancement suivant). */
export function quitOnboarding(): Promise<void> {
  return invoke<void>("quit_onboarding");
}

// Nom de l'événement envoyé par le cœur pendant la vérification du micro (voir `mic_check.rs`).
const MIC_CHECK_EVENT = "mic-check";

/**
 * Ce que dit le cœur de la vérification du micro : le micro par défaut est ouvert (`ready`, avec
 * son nom), puis son niveau de crête de 0 à 1 (`level`, 20 fois par seconde) ; ou bien il n'y a
 * pas de micro, ou Windows refuse l'accès.
 */
export type MicCheckEvent =
  | { kind: "ready"; name: string }
  | { kind: "level"; level: number }
  | { kind: "no-microphone" }
  | { kind: "access-denied" };

/** Arrivée à l'étape 2 (ou « Vérifier de nouveau ») : le cœur ouvre le micro et envoie son nom et ses niveaux. */
export function startMicCheck(): Promise<void> {
  return invoke<void>("start_mic_check");
}

/** Départ de l'étape 2 : le cœur ferme le micro (le voyant de confidentialité de Windows s'éteint). */
export function stopMicCheck(): Promise<void> {
  return invoke<void>("stop_mic_check");
}

/** Ouvre la page du micro dans les paramètres de confidentialité de Windows. */
export function openMicSettings(): Promise<void> {
  return invoke<void>("open_mic_settings");
}

/** Écoute la vérification du micro. Renvoie la fonction qui arrête l'écoute. */
export function listenMicCheck(
  onEvent: (event: MicCheckEvent) => void,
): Promise<() => void> {
  return listen<MicCheckEvent>(MIC_CHECK_EVENT, (event) =>
    onEvent(event.payload),
  );
}
