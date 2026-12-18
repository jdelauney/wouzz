// US-011 (@integration) : la place et la taille de la bulle caméra gardées dans `settings.json`.

mod common;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_placement::BubblePlace;

const OLD_FILE: &str = r#"{"version": 1, "onboarding_done": true, "active_preset": "Tutoriel"}"#;

// Un `settings.json` d'avant US-011 (sans bulle) reste lu : l'accueil n'est pas rejoué
#[test]
fn old_settings_without_a_bubble_are_still_read() {
    let folder = TempFolder::new();
    folder.write_raw(OLD_FILE.as_bytes());

    let service = folder.service();

    assert!(!service.is_onboarding_needed());
    assert_eq!(service.camera_bubble(), None);
}

// La place gardée est reprise après une relance
#[test]
fn saved_bubble_place_is_found_again_after_a_relaunch() {
    let folder = TempFolder::new();
    folder.write_raw(OLD_FILE.as_bytes());
    let place = BubblePlace {
        x: 24,
        y: 700,
        diameter: 300,
    };
    folder
        .service()
        .save_camera_bubble(place)
        .expect("écriture");

    let relaunched = folder.service();

    assert_eq!(relaunched.camera_bubble(), Some(place));
    assert!(!relaunched.is_onboarding_needed());
}

// Taille modifiée à la main (999) : Wouzz démarre, taille ramenée à 800
#[test]
fn a_hand_edited_size_is_brought_back_to_800() {
    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version": 1, "onboarding_done": true, "active_preset": "Tutoriel",
            "camera_bubble": {"x": 10, "y": 20, "diameter": 999}}"#,
    );

    let service = folder.service();

    assert!(!service.is_onboarding_needed());
    assert_eq!(
        service.camera_bubble(),
        Some(BubblePlace {
            x: 10,
            y: 20,
            diameter: 800
        })
    );
}

#[test]
fn a_too_small_size_is_brought_back_to_120() {
    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version": 1, "onboarding_done": true, "active_preset": "Tutoriel",
            "camera_bubble": {"x": 10, "y": 20, "diameter": 5}}"#,
    );
    assert_eq!(
        folder.service().camera_bubble().map(|place| place.diameter),
        Some(120)
    );
}
