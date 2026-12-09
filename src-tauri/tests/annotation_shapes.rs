// US-030 (@integration) : les six formes d'annotation, calculées par le cœur. Zone inscrite d'un
// rectangle ou d'une ellipse dans tous les sens du glisser, forme trop petite écartée, pointe de
// flèche bornée, forme choisie à la molette seulement pendant le maintien (les chiffres passent à l'application).

mod common;

use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::CaptionOption;
use wouzz_lib::features::overlay::domain::annotation::{Annotations, Pen, ScreenArea, StrokePoint};
use wouzz_lib::features::overlay::domain::annotation_shape::{
    AnnotationShape, PixelRect, arrow_head,
};
use wouzz_lib::features::overlay::domain::shape_wheel::wheel_steps;
use wouzz_lib::features::overlay::{AnnotationsState, Effect, EffectsState};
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

/// Glisse de `from` à `to` avec `shape` et dit si une forme reste dessinée au relâchement.
fn drag(shape: AnnotationShape, from: StrokePoint, to: StrokePoint) -> bool {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, from, Pen::default(), shape);
    annotations.extend_stroke(to);
    annotations.end_stroke();
    annotations.drawable_on(SCREEN).count() == 1
}

// US-030-1 – Rectangle et ellipse : zone inscrite, quel que soit le sens du glisser
#[test]
fn inscribed_zone_is_the_same_in_every_direction() {
    let expected = PixelRect {
        left: 100.0,
        top: 50.0,
        right: 300.0,
        bottom: 200.0,
    };
    for (from, to) in [
        (at(100, 50), at(300, 200)),
        (at(300, 200), at(100, 50)),
        (at(300, 50), at(100, 200)),
        (at(100, 200), at(300, 50)),
    ] {
        assert_eq!(PixelRect::inscribed(from, to), expected);
    }
}

// US-030-3 – Un clic sans glisser, ou un glisser de 2 px, ne dessine rien
#[test]
fn a_shape_too_small_is_dropped() {
    for shape in AnnotationShape::ALL {
        assert!(!drag(shape, at(10, 10), at(10, 10)), "clic : {shape:?}");
        assert!(!drag(shape, at(10, 10), at(12, 10)), "2 px : {shape:?}");
    }
    for shape in AnnotationShape::ALL {
        assert!(drag(shape, at(10, 10), at(60, 40)), "glisser : {shape:?}");
    }
}

// US-030-1 – Une forme suit la souris : seuls l'appui et la position courante comptent
#[test]
fn a_shape_follows_the_pointer_with_two_points() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), Pen::default(), AnnotationShape::Arrow);
    annotations.extend_stroke(at(50, 20));
    annotations.extend_stroke(at(90, 60));
    let stroke = annotations.drawable_on(SCREEN).next().unwrap();
    assert_eq!(stroke.points(), [at(10, 10), at(90, 60)]);
    assert_eq!(stroke.shape(), AnnotationShape::Arrow);
}

// US-030-1 – Flèche très courte : la pointe reste lisible, sans dépasser le trait
#[test]
fn the_arrow_head_never_exceeds_the_shaft() {
    for length in [1, 4, 8, 40, 400] {
        let (start, end) = (at(100, 100), at(100 + length, 100));
        let head = arrow_head(start, end, 4.0).expect("deux points distincts");
        for (x, y) in head.wings {
            let distance = (x - end.x as f32).hypot(y - end.y as f32);
            assert!(distance <= length as f32 + 0.001, "longueur {length}");
            assert!(distance > 0.0);
            assert!(
                x >= start.x as f32 - 0.001,
                "la pointe passe derrière l'appui"
            );
        }
    }
    assert!(arrow_head(at(5, 5), at(5, 5), 4.0).is_none());
}

// US-030-1 (T76) – Molette avant : forme suivante ; en boucle sur les six formes
#[test]
fn wheel_forward_chooses_the_next_shape_in_a_loop() {
    let state = AnnotationsState::default();
    state.set_holding(true);
    let mut seen = vec![state.shape()];
    for _ in 0..6 {
        assert!(state.take_wheel(120), "retenue pendant le maintien");
        seen.push(state.shape());
    }
    let mut expected = AnnotationShape::ALL.to_vec();
    expected.push(AnnotationShape::Free);
    assert_eq!(seen, expected);
    // Vers l'arrière : la forme précédente, en boucle aussi.
    assert!(state.take_wheel(-120));
    assert_eq!(state.shape(), AnnotationShape::Ellipse);
}

// US-030-1 (T76) – Molette hors maintien : rien n'est retenu, la forme ne change pas
#[test]
fn wheel_outside_the_hold_does_nothing() {
    let state = AnnotationsState::default();
    assert!(!state.take_wheel(120));
    assert!(!state.take_wheel(-120));
    assert_eq!(state.shape(), AnnotationShape::Free);
    state.set_holding(true);
    assert!(state.take_wheel(120));
    state.set_holding(false);
    assert!(!state.take_wheel(120));
    assert_eq!(state.shape(), AnnotationShape::Line);
}

// US-030-1 (T76) – Pavé tactile : les crans fins s'additionnent jusqu'à un cran entier
#[test]
fn fine_wheel_notches_make_one_step_once_added_up() {
    assert_eq!(wheel_steps(0, 30), (0, 30));
    assert_eq!(wheel_steps(90, 30), (1, 0));
    assert_eq!(wheel_steps(-90, -30), (-1, 0));
    assert_eq!(
        wheel_steps(60, -30),
        (0, -30),
        "autre sens : on repart de zéro"
    );
}

fn shape_choice(name: &str) -> SettingValue {
    SettingValue::Choice(name.to_string())
}

// US-030 – Une valeur de forme inconnue dans settings.json donne « libre », sans perdre le reste
#[test]
fn unknown_shape_in_the_file_gives_free_and_keeps_the_rest() {
    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","captions_enabled":true,"appearance":{"annotations":{"color":"bleu","thickness":8,"shape":"spirale"}}}"#,
    );

    let service = folder.service();
    let annotations = service.appearance_state().current().annotations;

    assert_eq!(annotations.shape, AnnotationShape::Free);
    assert_eq!(
        annotations.thickness, 8,
        "le reste de la rubrique est gardé"
    );
    assert!(service.captions_enabled(), "le reste du fichier est gardé");
    assert!(!service.take_damage_to_report());
}

// US-030 – Une forme absente (fichier d'avant US-030) ou d'un autre genre donne aussi « libre »
#[test]
fn missing_or_mistyped_shape_gives_free() {
    for annotations in [r#"{"thickness":6}"#, r#"{"thickness":6,"shape":42}"#] {
        let folder = TempFolder::new();
        folder.write_raw(
            format!(
                r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","appearance":{{"annotations":{annotations}}}}}"#
            )
            .as_bytes(),
        );
        let loaded = folder.service().appearance_state().current().annotations;
        assert_eq!((loaded.shape, loaded.thickness), (AnnotationShape::Free, 6));
    }
}

// US-030-1 – La forme choisie dans les Réglages est gardée à la relance ; un nom inconnu est refusé
#[test]
fn chosen_shape_is_kept_at_relaunch_and_unknown_names_are_refused() {
    let folder = TempFolder::new();
    let service = folder.service();
    let state = service.appearance_state();

    let refused = [
        state.apply(Setting::AnnotationsShape, &shape_choice("spirale")),
        state.apply(Setting::AnnotationsShape, &SettingValue::Number(2)),
    ];
    assert!(refused.iter().all(Result::is_err));
    assert_eq!(state.current().annotations.shape, AnnotationShape::Free);

    state
        .apply(Setting::AnnotationsShape, &shape_choice("rectangle"))
        .unwrap();
    service.save_appearance().expect("écriture");

    let relaunched = folder.service().appearance_state().current();
    assert_eq!(relaunched.annotations.shape, AnnotationShape::Rectangle);
}

fn live_with(appearance: Appearance) -> LiveSettings {
    LiveSettings {
        effects: EffectsState::new(),
        system_sound: SystemSoundOption::default(),
        captions: CaptionOption::new(false),
        appearance: AppearanceState::new(appearance),
    }
}

// US-030 – Un préréglage porte la forme ; la changer lève « (modifié) »
#[test]
fn a_preset_carries_the_shape() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = PresetService::load(Arc::new(FilePresetsStore::new(folder.0.clone())));
    let mut appearance = Appearance::tutorial();
    appearance.annotations.shape = AnnotationShape::Ellipse;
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
    presets.create("Ovale", content).expect("création");

    let live = live_with(Appearance::tutorial());
    live.effects.set_switch(Effect::Camera, false);
    presets.choose("Ovale", &settings, &live, true);
    assert_eq!(
        live.appearance.current().annotations.shape,
        AnnotationShape::Ellipse
    );
    assert!(!presets.is_modified(&live));

    live.appearance.set_annotation_shape(AnnotationShape::Arrow);
    assert!(
        presets.is_modified(&live),
        "une autre forme : « (modifié) »"
    );
    presets
        .update_active(&settings, &live)
        .expect("mise à jour");
    let saved = PresetService::load(Arc::new(FilePresetsStore::new(folder.0.clone())))
        .content_of("Ovale")
        .expect("préréglage gardé");
    assert_eq!(saved.appearance.annotations.shape, AnnotationShape::Arrow);
}
