// US-007 (@integration) : l'accueil fermé avant « Terminer » ferme Wouzz et revient au lancement
// suivant ; « Terminer » le mémorise. Le dossier est un dossier temporaire unique.

use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use wouzz_lib::features::settings::SettingsService;
use wouzz_lib::features::settings::domain::onboarding_session::OnboardingSession;
use wouzz_lib::features::settings::infrastructure::settings_store::FileSettingsStore;

static NEXT_FOLDER: AtomicU32 = AtomicU32::new(0);

/// Dossier temporaire propre à un test, nettoyé quand il sort de portée.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let id = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("wouzz-onboarding-{}-{id}", process::id()));
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }

    fn service(&self) -> SettingsService {
        SettingsService::load(Arc::new(FileSettingsStore::new(self.0.clone())))
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn onboarding_closed_before_finish_quits_wouzz_and_comes_back_at_next_launch() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let session = OnboardingSession::default();
    assert!(settings.is_onboarding_needed());
    assert!(!settings.has_effects_at_launch());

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
    assert!(relaunched.has_effects_at_launch());
}
