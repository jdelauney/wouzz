// US-017 (@integration) : une bulle caméra qui se ferme d'elle-même ne déplace pas le préréglage.
// Le dossier est un dossier temporaire unique, supprimé à la fin du test.

mod common;

use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::CaptionOption;
use wouzz_lib::features::overlay::{Effect, EffectsState};
use wouzz_lib::features::recording::SystemSoundOption;
use wouzz_lib::features::settings::domain::appearance::{Appearance, Setting, SettingValue};
use wouzz_lib::features::settings::domain::appearance_state::AppearanceState;
use wouzz_lib::features::settings::domain::preset_book::{EffectSwitches, PresetContent};
use wouzz_lib::features::settings::infrastructure::presets_store::FilePresetsStore;
use wouzz_lib::features::settings::preset_live::LiveSettings;
use wouzz_lib::features::settings::preset_service::PresetService;

/// Un préréglage qui veut la bulle caméra allumée.
fn preset_with_camera() -> PresetContent {
    PresetContent {
        effects: EffectSwitches {
            ring: true,
            click_effects: true,
            key_display: false,
            spotlight: false,
            camera: true,
        },
        appearance: Appearance::tutorial(),
        system_sound: false,
        captions: false,
    }
}

/// Les réglages en vie au départ : bulle caméra coupée.
fn live_tutorial() -> LiveSettings {
    let effects = EffectsState::new();
    effects.set_switch(Effect::Camera, false);
    LiveSettings {
        effects,
        system_sound: SystemSoundOption::default(),
        captions: CaptionOption::new(false),
        appearance: AppearanceState::new(Appearance::tutorial()),
    }
}

fn service_in(folder: &TempFolder) -> PresetService {
    PresetService::load(Arc::new(FilePresetsStore::new(folder.0.clone())))
}

// US-017 – Bulle fermée par Wouzz : pas de « (modifié) », et « Mettre à jour » garde la caméra du préréglage
#[test]
fn bubble_closed_by_wouzz_is_not_modified_and_update_keeps_the_preset_camera() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);
    presets
        .create("Bulle", preset_with_camera())
        .expect("création");
    let live = live_tutorial();
    presets.choose("Bulle", &settings, &live, true);

    // Le panneau allume la bulle ; la webcam est absente, la bulle se ferme et son interrupteur revient à coupé.
    live.effects.set_switch(Effect::Camera, true);
    live.effects.set_switch(Effect::Camera, false);
    presets.settle_camera_switch(false);
    assert!(
        !presets.is_modified(&live),
        "la bulle fermée par Wouzz ne fait pas « (modifié) »"
    );

    // Un autre réglage change : « Mettre à jour » garde la caméra enregistrée, pas la position de la bulle.
    live.appearance
        .apply(Setting::RingSize, &SettingValue::Number(32))
        .expect("réglage");
    assert!(presets.is_modified(&live));
    presets
        .update_active(&settings, &live)
        .expect("mise à jour");
    let saved = service_in(&folder)
        .content_of("Bulle")
        .expect("préréglage gardé");
    assert!(saved.effects.camera, "la caméra du préréglage est gardée");
    assert_eq!(saved.appearance.ring.size, 32);
    assert!(!presets.is_modified(&live));

    // Le créateur rallume la bulle : elle compte de nouveau. Allumée, elle correspond au préréglage ;
    // éteinte ensuite, elle s'en écarte et lève « (modifié) ».
    live.effects.set_switch(Effect::Camera, true);
    assert!(!presets.is_modified(&live));
    live.effects.set_switch(Effect::Camera, false);
    assert!(presets.is_modified(&live));
}
