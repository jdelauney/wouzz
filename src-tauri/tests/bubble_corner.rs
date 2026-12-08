// US-032 (@integration) : la bulle caméra dans un coin de l'écran (Ctrl + Maj + 1 à 4), calculée par le cœur.
// Coin dans la zone de travail, ombre comprise, bulle masquée, raccourcis d'origine et leurs conflits.

mod common;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_corner::{BubbleCorner, corner_place};
use wouzz_lib::features::camera::domain::bubble_placement::{BubblePlace, WorkArea, shadow_margin};
use wouzz_lib::features::camera::domain::bubble_rules::{accepts_corner_shortcut, is_bubble_shown};
use wouzz_lib::features::camera::domain::bubble_shape::BubbleShape;
use wouzz_lib::features::input::domain::shortcut::{ShortcutAction, ShortcutError, ShortcutMap};

const LAPTOP: WorkArea = WorkArea {
    left: 0,
    top: 0,
    width: 1366,
    height: 768,
};

// Barre des tâches en bas : la zone de travail s'arrête à 1040 px sur un écran de 1080 px
const WITH_TASKBAR: WorkArea = WorkArea {
    left: 0,
    top: 0,
    width: 1920,
    height: 1040,
};

fn bubble_of(shape: BubbleShape, diameter: u32, place: BubblePlace) -> (i64, i64, i64, i64) {
    let width = i64::from(shape.width_for(diameter));
    (
        i64::from(place.x),
        i64::from(place.y),
        i64::from(place.x) + width,
        i64::from(place.y) + i64::from(diameter),
    )
}

// T67 – coin dans la zone de travail : le coin 4 reste au-dessus de la barre des tâches
#[test]
fn the_bottom_right_corner_stays_above_the_taskbar() {
    let place = corner_place(
        BubbleCorner::BottomRight,
        BubbleShape::Round,
        200,
        WITH_TASKBAR,
        0,
    );
    assert_eq!((place.x, place.y, place.diameter), (1696, 816, 200));
    let (_, _, right, bottom) = bubble_of(BubbleShape::Round, 200, place);
    assert!(bottom <= 1040 && right <= 1920);

    let top_left = corner_place(
        BubbleCorner::TopLeft,
        BubbleShape::Round,
        200,
        WITH_TASKBAR,
        0,
    );
    assert_eq!((top_left.x, top_left.y), (24, 24));
    let top_right = corner_place(
        BubbleCorner::TopRight,
        BubbleShape::Round,
        200,
        WITH_TASKBAR,
        0,
    );
    assert_eq!((top_right.x, top_right.y), (1696, 24));
    let bottom_left = corner_place(
        BubbleCorner::BottomLeft,
        BubbleShape::Round,
        200,
        WITH_TASKBAR,
        0,
    );
    assert_eq!((bottom_left.x, bottom_left.y), (24, 816));
}

// T67 – deuxième écran à gauche et plus haut : le coin suit la zone de travail de cet écran
#[test]
fn a_corner_follows_the_work_area_of_the_screen_that_holds_the_bubble() {
    let second = WorkArea {
        left: -1920,
        top: 100,
        width: 1920,
        height: 1000,
    };
    let place = corner_place(
        BubbleCorner::BottomRight,
        BubbleShape::RoundedSquare,
        200,
        second,
        0,
    );
    assert_eq!((place.x, place.y), (-224, 876));
    let place = corner_place(
        BubbleCorner::TopLeft,
        BubbleShape::RoundedSquare,
        200,
        second,
        0,
    );
    assert_eq!((place.x, place.y), (-1896, 124));
}

// T67 – coin avec ombre : l'ombre reste entière à l'écran, dans chaque coin, pour chaque forme
#[test]
fn every_corner_keeps_the_shadow_inside_the_work_area() {
    let margin = shadow_margin(true);
    for shape in [
        BubbleShape::Round,
        BubbleShape::RoundedSquare,
        BubbleShape::Rectangle,
    ] {
        for corner in [
            BubbleCorner::TopLeft,
            BubbleCorner::TopRight,
            BubbleCorner::BottomLeft,
            BubbleCorner::BottomRight,
        ] {
            let place = corner_place(corner, shape, 300, LAPTOP, margin);
            let (left, top, right, bottom) = bubble_of(shape, 300, place);
            let margin = i64::from(margin);
            assert!(left >= margin && top >= margin, "{corner:?} {shape:?}");
            assert!(
                right + margin <= 1366 && bottom + margin <= 768,
                "{corner:?} {shape:?}"
            );
        }
    }
    // Une ombre plus grande que la petite marge du bord l'emporte.
    let wide = corner_place(BubbleCorner::TopLeft, BubbleShape::Round, 200, LAPTOP, 40);
    assert_eq!((wide.x, wide.y), (40, 40));
}

// T67 – bulle masquée : un raccourci de coin ne fait rien (ni masquée, ni en cours d'ouverture)
#[test]
fn a_corner_shortcut_does_nothing_while_the_bubble_is_hidden_or_busy() {
    assert!(accepts_corner_shortcut(is_bubble_shown(true, true), false));
    assert!(!accepts_corner_shortcut(
        is_bubble_shown(false, true),
        false
    ));
    assert!(!accepts_corner_shortcut(
        is_bubble_shown(true, false),
        false
    ));
    assert!(!accepts_corner_shortcut(is_bubble_shown(true, true), true));
}

// T67 – raccourcis d'origine Ctrl + Maj + 1 à 4, refus s'ils sont déjà pris, fichier sans ces actions
#[test]
fn corner_shortcuts_start_on_ctrl_shift_1_to_4_and_are_protected_by_the_conflict_rule() {
    let labels: Vec<String> = [
        ShortcutAction::BubbleTopLeft,
        ShortcutAction::BubbleTopRight,
        ShortcutAction::BubbleBottomLeft,
        ShortcutAction::BubbleBottomRight,
    ]
    .iter()
    .map(|action| action.origin().label())
    .collect();
    assert_eq!(
        labels,
        [
            "Ctrl + Maj + 1",
            "Ctrl + Maj + 2",
            "Ctrl + Maj + 3",
            "Ctrl + Maj + 4"
        ]
    );

    let taken =
        ShortcutMap::default().with(ShortcutAction::Zoom, ShortcutAction::BubbleTopLeft.origin());
    assert_eq!(
        taken,
        Err(ShortcutError::TakenBy(ShortcutAction::BubbleTopLeft))
    );

    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","shortcuts":{"zoom":{"ctrl":true,"alt":true,"key":90},"bubble_bottom_right":{"ctrl":true,"alt":true,"key":52}}}"#,
    );
    let table = folder.service().shortcuts();
    assert_eq!(
        table.get(ShortcutAction::BubbleTopLeft),
        ShortcutAction::BubbleTopLeft.origin()
    );
    assert_eq!(
        table.get(ShortcutAction::BubbleBottomRight).label(),
        "Ctrl + Alt + 4"
    );
}
