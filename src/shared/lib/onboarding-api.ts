import { invoke } from "@tauri-apps/api/core";

// Seul point de passage entre la fenêtre d'accueil et le cœur Rust : les composants n'appellent
// jamais `invoke` directement. Le cœur vérifie lui-même que l'appel vient de la fenêtre « onboarding ».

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
