// US-012 : la case « Sous-titres » gardée dans `settings.json`. Un fichier d'avant US-012 reste lu.

mod common;

use common::TempFolder;

const OLD_FILE: &str = r#"{"version": 1, "onboarding_done": true, "active_preset": "Tutoriel"}"#;

// Un ancien `settings.json` (sans la case) reste lu : décochée, accueil non rejoué
#[test]
fn old_settings_without_the_captions_field_are_read_as_unchecked() {
    let folder = TempFolder::new();
    folder.write_raw(OLD_FILE.as_bytes());

    let service = folder.service();

    assert!(!service.captions_enabled());
    assert!(!service.is_onboarding_needed());
}

// Wouzz relancé : « Sous-titres » toujours coché
#[test]
fn the_checked_box_is_found_again_after_a_relaunch() {
    let folder = TempFolder::new();
    folder.write_raw(OLD_FILE.as_bytes());
    folder
        .service()
        .save_captions_enabled(true)
        .expect("écriture");

    assert!(folder.service().captions_enabled());

    folder
        .service()
        .save_captions_enabled(false)
        .expect("écriture");
    assert!(!folder.service().captions_enabled());
}
