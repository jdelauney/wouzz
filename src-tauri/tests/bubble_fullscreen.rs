// US-032 (@integration) : la webcam en plein écran (Ctrl + Alt + Pavé 0), décidée par le cœur. 0 sans effet une
// fois en plein écran, retour à la taille d'avant, plein écran jamais gardé, raccourci d'origine.

mod common;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_corner::BubbleCorner;
use wouzz_lib::features::camera::domain::bubble_fullscreen::BubbleFullscreen;
use wouzz_lib::features::camera::domain::bubble_placement::{BubblePlace, WorkArea};
use wouzz_lib::features::camera::domain::bubble_shape::BubbleShape;
use wouzz_lib::features::input::domain::shortcut::{ShortcutAction, ShortcutError, ShortcutMap};

const SCREEN: WorkArea = WorkArea {
    left: 1920,
    top: 0,
    width: 2560,
    height: 1440,
};

const BUBBLE: BubblePlace = BubblePlace {
    x: 2000,
    y: 100,
    diameter: 260,
};

#[test]
fn fullscreen_covers_the_whole_screen_of_the_bubble() {
    let (place, width) = BubbleFullscreen::place_on(SCREEN);
    assert_eq!(
        (place.x, place.y, place.diameter, width),
        (1920, 0, 1440, 2560)
    );
}

// T68 – plein écran : 0 sans effet (le second appel ne change rien et garde la place d'avant)
#[test]
fn fullscreen_shortcut_does_nothing_when_already_fullscreen() {
    let mut state = BubbleFullscreen::default();
    assert!(state.enter(BUBBLE));
    let (full, _) = BubbleFullscreen::place_on(SCREEN);
    assert!(!state.enter(full));
    assert_eq!(state.diameter_back(full.diameter), 260);
    assert!(state.is_active());
}

// T68 – retour à la taille d'avant : un coin ramène la bulle à son diamètre, dans ce coin
#[test]
fn a_corner_brings_the_bubble_back_to_its_size_from_before() {
    let mut state = BubbleFullscreen::default();
    state.enter(BUBBLE);
    let diameter = state.diameter_back(1440);
    assert_eq!(diameter, 260);
    assert_eq!(state.leave(), Some(BUBBLE));
    assert!(!state.is_active());
    let back = BubbleCorner::BottomRight.place(BubbleShape::Round, diameter, SCREEN, 21, false);
    assert_eq!((back.x, back.y, back.diameter), (4196, 1156, 260));
    // Hors plein écran, la taille est celle qu'a la bulle.
    assert_eq!(state.diameter_back(300), 300);
}

// T68 – plein écran jamais gardé : aucune place à écrire, et la place gardée reste celle d'avant
#[test]
fn fullscreen_is_never_kept_and_the_place_from_before_stays() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let mut state = BubbleFullscreen::default();
    let kept = state
        .place_to_keep(BUBBLE)
        .expect("hors plein écran, la place est gardée");
    settings.save_camera_bubble(kept).unwrap();

    state.enter(BUBBLE);
    let (full, _) = BubbleFullscreen::place_on(SCREEN);
    assert_eq!(state.place_to_keep(full), None);

    // Wouzz relancé en plein écran : les réglages relus donnent la place d'avant.
    assert_eq!(folder.service().camera_bubble(), Some(BUBBLE));
}

// T68 – raccourci d'origine Ctrl + Alt + Pavé 0 (pavé numérique), protégé par la règle des conflits
#[test]
fn fullscreen_shortcut_starts_on_ctrl_alt_numpad_0_and_is_protected_by_the_conflict_rule() {
    assert_eq!(
        ShortcutAction::BubbleFullscreen.origin().label(),
        "Ctrl + Alt + Pavé 0"
    );
    let taken = ShortcutMap::default().with(
        ShortcutAction::Zoom,
        ShortcutAction::BubbleFullscreen.origin(),
    );
    assert_eq!(
        taken,
        Err(ShortcutError::TakenBy(ShortcutAction::BubbleFullscreen))
    );
    // Les actions de la bulle s'ajoutent à la fin (le prompteur, ensuite : lire, puis revenir au début) : les identifiants Win32 des autres ne bougent pas.
    let rank = ShortcutAction::ALL
        .iter()
        .position(|action| *action == ShortcutAction::BubbleFullscreen);
    assert_eq!(rank, Some(ShortcutAction::ALL.len() - 4));
}
