// US-007 (@integration) : les réglages gardés dans `settings.json`. Le dossier est un dossier
// temporaire unique, supprimé à la fin de chaque test.

mod common;

use common::TempFolder;
use wouzz_lib::features::settings::domain::presets::Preset;
use wouzz_lib::features::settings::infrastructure::settings_store::FileSettingsStore;
use wouzz_lib::features::settings::{Settings, SettingsService, SettingsStore};

fn assert_first_launch_with_tutorial(service: &SettingsService) {
    assert!(service.is_onboarding_needed());
    assert_eq!(service.builtin_preset(), Preset::tutorial());
}

// US-007-2 – Relance après l'accueil : pas d'accueil, « Tutoriel » toujours actif
#[test]
fn relaunch_after_onboarding_shows_no_onboarding_and_keeps_tutorial() {
    let folder = TempFolder::new();
    folder.service().mark_onboarding_done().expect("écriture");

    let relaunched = folder.service();

    assert!(!relaunched.is_onboarding_needed());
    assert_eq!(relaunched.builtin_preset(), Preset::tutorial());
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
fn unknown_version_or_impossible_preset_name_restarts_on_defaults() {
    let unknown = [
        r#"{"version": 2, "onboarding_done": true, "active_preset": "Tutoriel"}"#,
        r#"{"version": 1, "onboarding_done": true, "active_preset": "Deux
lignes"}"#,
        r#"{"version": 1, "onboarding_done": true, "active_preset": " "}"#,
    ];
    for content in unknown {
        let folder = TempFolder::new();
        folder.write_raw(content.as_bytes());
        assert_first_launch_with_tutorial(&folder.service());
    }
}

// US-017 : un nom possible mais absent de `presets.json` n'abîme pas les réglages (l'accueil reste fait) ;
// le lancement le remplace par « Tutoriel » (voir `PresetService::settle_active`).
#[test]
fn possible_preset_name_is_kept_and_tutorial_stays_the_active_preset_meanwhile() {
    let folder = TempFolder::new();
    folder.write_raw(br#"{"version": 1, "onboarding_done": true, "active_preset": "Formation"}"#);

    let service = folder.service();

    assert!(!service.is_onboarding_needed());
    assert_eq!(service.active_preset_name(), "Formation");
    assert_eq!(service.builtin_preset(), Preset::tutorial());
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

// US-016 (C4) : un contenu illisible est un fichier abîmé.
#[test]
fn unreadable_content_is_declared_damaged() {
    let folder = TempFolder::new();
    folder.write_raw(b"n'importe quel texte");
    assert!(
        FileSettingsStore::new(folder.0.clone())
            .load_checked()
            .was_damaged
    );
}

// US-016 (C4) : une erreur d'E/S (fichier verrouillé) n'est pas un fichier abîmé, et le fichier n'est
// jamais réécrit tant qu'il n'a pas été lu.
#[cfg(windows)]
#[test]
fn locked_file_is_not_declared_damaged_and_is_never_overwritten() {
    use std::os::windows::fs::OpenOptionsExt;
    let folder = TempFolder::new();
    let original = br#"{"version": 1, "onboarding_done": true, "active_preset": "Tutoriel"}"#;
    folder.write_raw(original);
    // Verrou : aucun partage autorisé, la lecture échoue pour une raison d'E/S.
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(folder.file())
        .expect("verrou de test");
    let store = FileSettingsStore::new(folder.0.clone());
    let loaded = store.load_checked();
    assert!(!loaded.was_damaged);
    assert!(
        loaded.settings.onboarding_done,
        "fichier présent : accueil déjà fait"
    );
    assert_eq!(
        loaded.settings,
        Settings {
            onboarding_done: true,
            ..Settings::default()
        }
    );
    assert!(
        store.save(&Settings::default()).is_err(),
        "fichier non lu : pas d'écriture"
    );
    drop(lock);
    assert_eq!(std::fs::read(folder.file()).expect("lecture"), original);
}

// US-016 (C4) : une erreur d'E/S passagère est réessayée, et le fichier est alors lu normalement.
#[cfg(windows)]
#[test]
fn a_lock_released_during_the_retries_is_read_normally() {
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::mpsc;
    let folder = TempFolder::new();
    folder.write_raw(br#"{"version": 1, "onboarding_done": true, "active_preset": "Tutoriel"}"#);
    let path = folder.file();
    let (locked, is_locked) = mpsc::channel();
    let releaser = std::thread::spawn(move || {
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("verrou de test");
        locked.send(()).expect("signal");
        std::thread::sleep(std::time::Duration::from_millis(30));
        drop(lock);
    });
    is_locked.recv().expect("verrou pris");
    let loaded = FileSettingsStore::new(folder.0.clone()).load_checked();
    releaser.join().expect("fil de test");
    assert!(!loaded.was_damaged);
    assert!(loaded.settings.onboarding_done, "relu après la reprise");
}

// US-041 (T106) – Vérification au lancement coupée : le choix est relu après une relance
#[test]
fn disabled_update_check_is_read_back_after_relaunch() {
    let folder = TempFolder::new();
    assert!(folder.service().check_updates_at_startup());

    folder
        .service()
        .save_check_updates_at_startup(false)
        .expect("écriture");

    assert!(!folder.service().check_updates_at_startup());
}
