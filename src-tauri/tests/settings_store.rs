// US-007 (@integration) : les réglages gardés dans `settings.json`. Le dossier est un dossier
// temporaire unique, supprimé à la fin de chaque test.

mod common;

use common::TempFolder;
use wouzz_lib::features::settings::domain::presets::Preset;
use wouzz_lib::features::settings::infrastructure::settings_store::FileSettingsStore;
use wouzz_lib::features::settings::{Settings, SettingsService, SettingsStore};

fn assert_first_launch_with_tutorial(service: &SettingsService) {
    assert!(service.is_onboarding_needed());
    assert_eq!(service.active_preset(), Preset::tutorial());
}

// US-007-2 – Relance après l'accueil : pas d'accueil, « Tutoriel » toujours actif
#[test]
fn relaunch_after_onboarding_shows_no_onboarding_and_keeps_tutorial() {
    let folder = TempFolder::new();
    folder.service().mark_onboarding_done().expect("écriture");

    let relaunched = folder.service();

    assert!(!relaunched.is_onboarding_needed());
    assert_eq!(relaunched.active_preset(), Preset::tutorial());
    assert!(!folder.0.join("settings.json.tmp").exists());
}

#[test]
fn first_launch_without_file_shows_onboarding_with_tutorial() {
    let folder = TempFolder::new();
    assert_first_launch_with_tutorial(&folder.service());
}

// US-007-2 – Réglages illisibles : Wouzz repart sur « Tutoriel » sans planter
#[test]
fn unreadable_settings_restart_on_tutorial_without_crashing() {
    let damaged: [&[u8]; 6] = [
        b"n'importe quel texte",
        b"{\"version\": 1, \"onboarding_done\": tr",
        b"",
        b"\xff\xfe\x00\x80",
        b"{\"version\": 1, \"onboarding_done\": \"oui\", \"active_preset\": \"Tutoriel\"}",
        b"[]",
    ];
    for content in damaged {
        let folder = TempFolder::new();
        folder.write_raw(content);
        assert_first_launch_with_tutorial(&folder.service());
    }
}

#[test]
fn unknown_version_or_preset_restarts_on_defaults() {
    let unknown = [
        r#"{"version": 2, "onboarding_done": true, "active_preset": "Tutoriel"}"#,
        r#"{"version": 1, "onboarding_done": true, "active_preset": "Inconnu"}"#,
    ];
    for content in unknown {
        let folder = TempFolder::new();
        folder.write_raw(content.as_bytes());
        assert_first_launch_with_tutorial(&folder.service());
    }
}

#[test]
fn oversized_file_is_ignored() {
    let folder = TempFolder::new();
    folder.write_raw(&vec![b' '; 70 * 1024]);
    assert_eq!(
        FileSettingsStore::new(folder.0.clone()).load(),
        Settings::default()
    );
}
