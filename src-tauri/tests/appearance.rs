// US-016 (@integration) : les réglages d'apparence des effets, bornés par le cœur et gardés dans
// `settings.json`. Le dossier est un dossier temporaire unique, supprimé à la fin de chaque test.

mod common;

use std::sync::Arc;
use std::thread;

use common::TempFolder;
use wouzz_lib::features::settings::domain::appearance::{
    Appearance, PaletteColor, Section, Setting, SettingValue,
};
use wouzz_lib::features::settings::domain::presets::Preset;

fn number(value: i64) -> SettingValue {
    SettingValue::Number(value)
}

fn blue() -> SettingValue {
    SettingValue::Choice("bleu".to_string())
}

// US-016-1 – Une valeur reste toujours dans ses bornes, même envoyée hors bornes
#[test]
fn value_is_bounded_when_received() {
    let folder = TempFolder::new();
    let service = folder.service();
    let state = service.appearance_state();

    let too_big = state.apply(Setting::RingSize, &number(999)).unwrap();
    let too_small = state.apply(Setting::RingThickness, &number(-3)).unwrap();
    let way_below = state.apply(Setting::RingOpacity, &number(0)).unwrap();

    assert_eq!(too_big.ring.size, 96);
    assert_eq!(too_small.ring.thickness, 2);
    assert_eq!(way_below.ring.opacity, 30);
    assert_eq!(state.current(), way_below);
}

// US-016-4 – « Rétablir » ne touche qu'à la rubrique demandée (et à rien d'autre dans le fichier)
#[test]
fn reset_touches_only_one_section() {
    let folder = TempFolder::new();
    let service = folder.service();
    service.save_captions_enabled(true).expect("écriture");
    let state = service.appearance_state();
    state.apply(Setting::RingColor, &blue()).unwrap();
    state.apply(Setting::RingSize, &number(32)).unwrap();
    service.save_appearance().expect("écriture");

    let restored = state.reset(Section::Ring);
    service.save_appearance().expect("écriture");

    assert_eq!(restored, Preset::tutorial().appearance());
    let relaunched = folder.service();
    assert_eq!(
        relaunched.appearance_state().current(),
        Appearance::tutorial()
    );
    assert!(
        relaunched.captions_enabled(),
        "le reste du fichier est gardé"
    );
}

// US-016-2 – Relance : l'anneau est toujours bleu, 32 px
#[test]
fn settings_are_read_again_at_relaunch() {
    let folder = TempFolder::new();
    let service = folder.service();
    let state = service.appearance_state();
    state.apply(Setting::RingColor, &blue()).unwrap();
    state.apply(Setting::RingSize, &number(32)).unwrap();
    service.save_appearance().expect("écriture");

    let ring = folder.service().appearance_state().current().ring;

    assert_eq!((ring.color, ring.size), (PaletteColor::Bleu, 32));
}

// US-016 – Un fichier d'avant les Réglages (sans `appearance`) donne les valeurs du « Tutoriel »
#[test]
fn old_settings_without_appearance_give_the_tutorial_values() {
    let folder = TempFolder::new();
    folder.write_raw(br#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel"}"#);

    let service = folder.service();

    assert_eq!(service.appearance_state().current(), Appearance::tutorial());
    assert!(
        !service.is_onboarding_needed(),
        "le reste du fichier est lu"
    );
}

// US-016 – Un fichier modifié à la main ne fait jamais sortir une valeur de ses bornes
#[test]
fn file_values_out_of_bounds_are_brought_back_when_read() {
    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel",
            "appearance":{"ring":{"color":"rouge","size":999,"thickness":3,"opacity":100}}}"#,
    );

    let ring = folder.service().appearance_state().current().ring;

    assert_eq!(
        (ring.color, ring.size, ring.thickness),
        (PaletteColor::Rouge, 96, 3)
    );
}

// Cas limite – Curseur glissé vite : appliqué à chaque valeur, le fichier n'est écrit qu'à la fin du geste
#[test]
fn file_is_written_only_when_the_gesture_ends() {
    let folder = TempFolder::new();
    let service = folder.service();
    let state = service.appearance_state();
    let version_before = state.version();

    for size in 24..=96 {
        state.apply(Setting::RingSize, &number(size)).unwrap();
    }
    assert!(!folder.file().exists(), "rien n'est écrit pendant le geste");
    assert_eq!(
        state.version(),
        version_before + 73,
        "le calque voit chaque valeur"
    );

    service.save_appearance().expect("écriture");
    assert!(folder.file().exists());
}

// Une pastille ou une valeur d'un autre genre est refusée, sans rien changer
#[test]
fn unknown_color_or_wrong_kind_is_refused() {
    let folder = TempFolder::new();
    let state = folder.service().appearance_state();

    let unknown = state.apply(Setting::RingColor, &SettingValue::Choice("kaki".into()));
    let wrong_kind = state.apply(Setting::RingSize, &SettingValue::Choice("gros".into()));

    assert!(unknown.is_err() && wrong_kind.is_err());
    assert_eq!(state.current(), Appearance::tutorial());
}

// Deux écritures en même temps ne s'écrasent pas : les deux changements sont dans le fichier
#[test]
fn simultaneous_saves_do_not_overwrite_each_other() {
    for _ in 0..20 {
        let folder = TempFolder::new();
        let service = Arc::new(folder.service());
        service
            .appearance_state()
            .apply(Setting::RingSize, &number(40))
            .unwrap();
        let by_captions = Arc::clone(&service);
        let captions = thread::spawn(move || by_captions.save_captions_enabled(true));
        let appearance = service.save_appearance();
        captions.join().unwrap().expect("écriture");
        appearance.expect("écriture");

        let relaunched = folder.service();
        assert!(relaunched.captions_enabled());
        assert_eq!(relaunched.appearance_state().current().ring.size, 40);
    }
}
