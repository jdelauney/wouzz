// US-030 (@integration) : l'effacement automatique des annotations. Le temps est passé en paramètre
// (aucune horloge réelle) : un trait s'efface en fondu une fois le délai passé, « Jamais » garde les
// traits, un délai hors bornes est ramené, et le préréglage porte le délai.

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::TempFolder;
use wouzz_lib::features::captions::CaptionOption;
use wouzz_lib::features::overlay::domain::annotation::fade::FADE_DURATION;
use wouzz_lib::features::overlay::domain::annotation::{Annotations, Pen, ScreenArea, StrokePoint};
use wouzz_lib::features::overlay::domain::annotation_shape::AnnotationShape;
use wouzz_lib::features::overlay::{Effect, EffectsState};
use wouzz_lib::features::recording::SystemSoundOption;
use wouzz_lib::features::settings::domain::appearance::{Appearance, Setting, SettingValue};
use wouzz_lib::features::settings::domain::appearance_state::AppearanceState;
use wouzz_lib::features::settings::domain::preset_book::{EffectSwitches, PresetContent};
use wouzz_lib::features::settings::infrastructure::presets_store::FilePresetsStore;
use wouzz_lib::features::settings::preset_live::LiveSettings;
use wouzz_lib::features::settings::preset_service::PresetService;

const SCREEN: ScreenArea = ScreenArea {
    left: 0,
    top: 0,
    right: 1920,
    bottom: 1080,
};

fn at(x: i32, y: i32) -> StrokePoint {
    StrokePoint { x, y }
}

fn live_with(appearance: Appearance) -> LiveSettings {
    LiveSettings {
        effects: EffectsState::new(),
        system_sound: SystemSoundOption::default(),
        captions: CaptionOption::new(false),
        appearance: AppearanceState::new(appearance),
    }
}

/// Un trait terminé à `finished_at`, avec le délai `clear_after` (aucun : « Jamais »).
fn annotations_finished(finished_at: Instant, clear_after: Option<Duration>) -> Annotations {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), Pen::default(), AnnotationShape::Line);
    annotations.extend_stroke(at(60, 40));
    annotations.end_stroke_at(finished_at, clear_after);
    annotations
}

fn visible_count(annotations: &Annotations, now: Instant) -> usize {
    annotations.visible_on(SCREEN, now).count()
}

// US-030 – Un trait s'efface en fondu une fois le délai passé, un trait plus récent reste
#[test]
fn a_stroke_fades_after_the_delay_and_a_newer_one_stays() {
    let start = Instant::now();
    let delay = Some(Duration::from_secs(3));
    let mut annotations = annotations_finished(start, delay);
    let newer = start + Duration::from_secs(2);
    annotations.begin_stroke(SCREEN, at(100, 100), Pen::default(), AnnotationShape::Line);
    annotations.extend_stroke(at(160, 140));
    annotations.end_stroke_at(newer, delay);

    let before_delay = start + Duration::from_millis(2999);
    assert_eq!(visible_count(&annotations, before_delay), 2);
    assert!(!annotations.is_fading(before_delay));

    let mid_fade = start + Duration::from_secs(3) + FADE_DURATION / 2;
    let opacities: Vec<f32> = annotations
        .visible_on(SCREEN, mid_fade)
        .map(|(_, opacity)| opacity)
        .collect();
    assert_eq!(opacities.len(), 2);
    assert!((opacities[0] - 0.5).abs() < 0.01, "fondu à mi-chemin");
    assert_eq!(opacities[1], 1.0, "le trait plus récent reste entier");
    assert!(annotations.is_fading(mid_fade));
    assert!(!annotations.drop_faded(mid_fade));

    let faded = start + Duration::from_secs(3) + FADE_DURATION;
    assert_eq!(visible_count(&annotations, faded), 1);
    assert!(annotations.drop_faded(faded));
    assert!(annotations.has_strokes(), "le trait récent est gardé");
    assert!(!annotations.is_fading(faded));

    let both_gone = newer + Duration::from_secs(3) + FADE_DURATION;
    assert!(annotations.drop_faded(both_gone));
    assert!(!annotations.has_strokes());
}

// US-030 – « Jamais » garde les traits, quel que soit le temps écoulé
#[test]
fn never_keeps_the_strokes() {
    let start = Instant::now();
    let mut annotations = annotations_finished(start, None);
    let much_later = start + Duration::from_secs(3600);
    assert_eq!(visible_count(&annotations, much_later), 1);
    assert!(!annotations.is_fading(much_later));
    assert!(!annotations.drop_faded(much_later));
    assert!(annotations.has_strokes());
}

// US-030 – Un trait en cours de tracé ne s'efface pas, et Échap efface tout
#[test]
fn an_open_stroke_stays_and_clearing_removes_everything() {
    let start = Instant::now();
    let mut annotations = annotations_finished(start, Some(Duration::from_secs(2)));
    annotations.begin_stroke(SCREEN, at(5, 5), Pen::default(), AnnotationShape::Free);
    annotations.extend_stroke(at(50, 50));
    let later = start + Duration::from_secs(60);
    assert_eq!(
        visible_count(&annotations, later),
        1,
        "le trait en cours reste"
    );
    annotations.clear();
    assert!(!annotations.has_strokes());
}

// US-030 – Un délai hors bornes est ramené à la plus proche ; « Jamais » par défaut ; texte refusé
#[test]
fn out_of_bounds_delay_is_brought_back() {
    let state = AppearanceState::new(Appearance::tutorial());
    assert_eq!(state.current().annotations.clear_after(), None);
    for (given, expected) in [(1, 2), (2, 2), (7, 7), (10, 10), (99, 10), (0, 0), (-4, 0)] {
        state
            .apply(Setting::AnnotationsClearAfter, &SettingValue::Number(given))
            .unwrap();
        assert_eq!(state.current().annotations.clear_after_secs, expected);
    }
    state
        .apply(Setting::AnnotationsClearAfter, &SettingValue::Number(5))
        .unwrap();
    assert_eq!(
        state.current().annotations.clear_after(),
        Some(Duration::from_secs(5))
    );
    assert!(
        state
            .apply(
                Setting::AnnotationsClearAfter,
                &SettingValue::Choice("3".to_string())
            )
            .is_err()
    );
    assert_eq!(state.current().annotations.clear_after_secs, 5);
}

// US-030 – Le délai est gardé à la relance ; une valeur inconnue du fichier donne « Jamais »
#[test]
fn the_delay_is_kept_at_relaunch_and_unknown_values_give_never() {
    let folder = TempFolder::new();
    let service = folder.service();
    service
        .appearance_state()
        .apply(Setting::AnnotationsClearAfter, &SettingValue::Number(4))
        .unwrap();
    service.save_appearance().expect("écriture");
    let relaunched = folder.service().appearance_state().current();
    assert_eq!(relaunched.annotations.clear_after_secs, 4);

    for raw in [r#""bientôt""#, "-3", "null"] {
        let folder = TempFolder::new();
        folder.write_raw(
            format!(
                r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","appearance":{{"annotations":{{"thickness":6,"clear_after_secs":{raw}}}}}}}"#
            )
            .as_bytes(),
        );
        let loaded = folder.service().appearance_state().current().annotations;
        assert_eq!((loaded.clear_after_secs, loaded.thickness), (0, 6), "{raw}");
    }
}

// US-030 – Un préréglage porte le délai d'effacement
#[test]
fn a_preset_carries_the_clear_after_delay() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = PresetService::load(Arc::new(FilePresetsStore::new(folder.0.clone())));
    let mut appearance = Appearance::tutorial();
    appearance.annotations.clear_after_secs = 6;
    let content = PresetContent {
        effects: EffectSwitches {
            ring: true,
            click_effects: true,
            key_display: false,
            spotlight: false,
            camera: false,
        },
        appearance,
        system_sound: false,
        captions: false,
    };
    presets.create("Éphémère", content).expect("création");

    let live = live_with(Appearance::tutorial());
    live.effects.set_switch(Effect::Camera, false);
    presets.choose("Éphémère", &settings, &live, true);
    assert_eq!(live.appearance.current().annotations.clear_after_secs, 6);
    assert!(!presets.is_modified(&live));

    live.appearance
        .apply(Setting::AnnotationsClearAfter, &SettingValue::Number(3))
        .unwrap();
    assert!(presets.is_modified(&live), "un autre délai : « (modifié) »");
}
