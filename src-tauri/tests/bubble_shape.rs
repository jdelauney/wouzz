// US-031 (@integration) : la forme de la bulle caméra, calculée par le cœur. Largeur du rectangle 16:9,
// place ramenée dans l'écran après un changement de forme, valeur inconnue du fichier, choix gardé.

mod common;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_placement::{
    BubblePlace, MAX_DIAMETER, WorkArea, keep_inside, reshaped,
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
