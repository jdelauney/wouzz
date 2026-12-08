// US-031 (@integration) : la forme de la bulle caméra, calculée par le cœur. Largeur du rectangle 16:9,
// place ramenée dans l'écran après un changement de forme, valeur inconnue du fichier, choix gardé.

mod common;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_placement::{
    BubblePlace, MAX_DIAMETER, WorkArea, keep_inside, reshaped, shadow_margin,
};
use wouzz_lib::features::camera::domain::bubble_shape::BubbleShape;
use wouzz_lib::features::settings::domain::appearance::{Setting, SettingValue};

const LAPTOP: WorkArea = WorkArea {
    left: 0,
    top: 0,
    width: 1366,
    height: 768,
};

// T65 – Rectangle de 400 px de haut sur un écran de 1366 px de large : 711 px de large, entier à l'écran
#[test]
fn a_400_px_rectangle_is_711_px_wide_and_fits_a_1366_px_screen() {
    let width = BubbleShape::Rectangle.width_for(MAX_DIAMETER);
    assert_eq!(width, 711);

    let dragged_right = BubblePlace {
        x: 1300,
        y: 100,
        diameter: MAX_DIAMETER,
    };
    let kept = keep_inside(dragged_right, BubbleShape::Rectangle, LAPTOP, 0);
    assert_eq!(i64::from(kept.x) + i64::from(width), 1366);
}

// T65 – Passage de rond à rectangle près du bord droit : la bulle est ramenée dans l'écran
#[test]
fn switching_to_a_rectangle_near_the_right_edge_brings_the_bubble_back_in() {
    let round = BubblePlace {
        x: 1366 - 24 - 200,
        y: 500,
        diameter: 200,
    };
    let wide = reshaped(round, 200, BubbleShape::Rectangle);
    assert!(
        wide.x < round.x,
        "le centre reste le même : elle s'étale des deux côtés"
    );
    assert_eq!(wide.y, round.y);

    let kept = keep_inside(wide, BubbleShape::Rectangle, LAPTOP, 0);
    let right = i64::from(kept.x) + i64::from(BubbleShape::Rectangle.width_for(200));
    assert!(kept.x >= 0 && right <= 1366);
    assert_eq!(kept.diameter, 200);
}

// T65 – Valeur inconnue dans settings.json : rond, sans perdre le reste du fichier
#[test]
fn unknown_shape_in_the_file_gives_round_and_keeps_the_rest() {
    for shape in [r#""triangle""#, "42"] {
        let folder = TempFolder::new();
        folder.write_raw(
            format!(
                r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","captions_enabled":true,"appearance":{{"camera":{{"shape":{shape}}}}}}}"#
            )
            .as_bytes(),
        );

        let service = folder.service();

        assert_eq!(
            service.appearance_state().current().camera.shape,
            BubbleShape::Round
        );
        assert!(service.captions_enabled(), "le reste du fichier est gardé");
        assert!(!service.take_damage_to_report());
    }
}

// US-031-3 – La forme choisie est gardée à la relance ; un nom inconnu est refusé
#[test]
fn chosen_shape_is_kept_at_relaunch_and_unknown_names_are_refused() {
    let folder = TempFolder::new();
    let service = folder.service();
    let state = service.appearance_state();
    let choice = |name: &str| SettingValue::Choice(name.to_string());

    assert!(
        state
            .apply(Setting::CameraShape, &choice("etoile"))
            .is_err()
    );
    assert_eq!(state.current().camera.shape, BubbleShape::Round);

    state
        .apply(Setting::CameraShape, &choice("rectangle"))
        .unwrap();
    service.save_appearance().expect("écriture");

    let relaunched = folder.service().appearance_state().current();
    assert_eq!(relaunched.camera.shape, BubbleShape::Rectangle);
}

// T66 – Ombre activée, bulle collée au bord : ombre entière à l'écran
#[test]
fn a_bubble_dragged_against_every_edge_keeps_its_shadow_inside_the_screen() {
    let margin = shadow_margin(true);
    assert_eq!(shadow_margin(false), 0);
    for (x, y) in [
        (1300, 100),
        (-200, 100),
        (500, -50),
        (500, 900),
        (9000, 9000),
    ] {
        let dragged = BubblePlace {
            x,
            y,
            diameter: 300,
        };
        let kept = keep_inside(dragged, BubbleShape::Rectangle, LAPTOP, margin);
        let right = i64::from(kept.x) + i64::from(BubbleShape::Rectangle.width_for(300));
        let bottom = i64::from(kept.y) + 300;
        assert!(
            i64::from(kept.x) >= i64::from(margin),
            "bord gauche : {x},{y}"
        );
        assert!(
            i64::from(kept.y) >= i64::from(margin),
            "bord haut : {x},{y}"
        );
        assert!(right + i64::from(margin) <= 1366, "bord droit : {x},{y}");
        assert!(bottom + i64::from(margin) <= 768, "bord bas : {x},{y}");
    }
}

// T66 – Valeur inconnue pour l'ombre : sans ombre, le reste du fichier est gardé
#[test]
fn unknown_shadow_in_the_file_means_no_shadow_and_keeps_the_rest() {
    for shadow in [r#""oui""#, "1", "null"] {
        let folder = TempFolder::new();
        folder.write_raw(
            format!(
                r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","captions_enabled":true,"appearance":{{"camera":{{"shape":"rectangle","shadow":{shadow}}}}}}}"#
            )
            .as_bytes(),
        );

        let service = folder.service();
        let camera = service.appearance_state().current().camera;

        assert!(!camera.shadow);
        assert_eq!(camera.shape, BubbleShape::Rectangle);
        assert!(service.captions_enabled());
        assert!(!service.take_damage_to_report());
    }
}

// US-031-3 – L'ombre choisie est gardée à la relance ; une valeur autre que 0 ou 1 est refusée
#[test]
fn chosen_shadow_is_kept_at_relaunch_and_other_values_are_refused() {
    let folder = TempFolder::new();
    let service = folder.service();
    let state = service.appearance_state();

    assert!(
        state
            .apply(Setting::CameraShadow, &SettingValue::Number(2))
            .is_err()
    );
    assert!(
        state
            .apply(Setting::CameraShadow, &SettingValue::Choice("oui".into()))
            .is_err()
    );
    assert!(!state.current().camera.shadow);

    state
        .apply(Setting::CameraShadow, &SettingValue::Number(1))
        .unwrap();
    service.save_appearance().expect("écriture");

    assert!(folder.service().appearance_state().current().camera.shadow);
}
