// US-007 (@integration) : l'accueil fermé avant « Terminer » ferme Wouzz et revient au lancement
// suivant ; « Terminer » le mémorise. Le dossier est un dossier temporaire unique.

mod common;

use common::TempFolder;
use wouzz_lib::features::settings::domain::onboarding_session::OnboardingSession;

// US-007-2 – Accueil fermé avant « Terminer » : Wouzz se ferme, l'accueil revient au lancement suivant
#[test]
fn onboarding_closed_before_finish_quits_wouzz_and_comes_back_at_next_launch() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let session = OnboardingSession::default();
    assert!(settings.is_onboarding_needed());
    assert!(!settings.effects_at_launch(&settings.builtin_preset().content()));

    // La croix ou Alt + F4 : Wouzz se ferme, aucune écriture.
    assert!(session.closing_quits_wouzz());

    assert!(!folder.0.join("settings.json").exists());
    let relaunched = folder.service();
    assert!(relaunched.is_onboarding_needed());
}

#[test]
fn finish_is_remembered_and_closing_afterwards_does_not_quit() {
    let folder = TempFolder::new();
    let session = OnboardingSession::default();

    assert!(session.finish());
    assert!(!session.finish());
    folder.service().mark_onboarding_done().expect("écriture");

    assert!(!session.closing_quits_wouzz());
    let relaunched = folder.service();
    assert!(!relaunched.is_onboarding_needed());
    assert!(relaunched.effects_at_launch(&relaunched.builtin_preset().content()));
}
