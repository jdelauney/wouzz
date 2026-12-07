// US-018 (@integration) : les raccourcis refusés (pris par une autre action de Wouzz, réservés par Windows)
// et « Rétablir » : le raccourci d'origine revient, ou le message dit pourquoi et l'actuel reste.

use wouzz_lib::features::input::domain::shortcut::{
    Shortcut, ShortcutAction, ShortcutError, ShortcutMap,
};

const KEY_G: u32 = 0x47;
const KEY_L: u32 = 0x4C;
const KEY_Z: u32 = 0x5A;
const KEY_TAB: u32 = 0x09;
const KEY_DELETE: u32 = 0x2E;
const KEY_ESCAPE: u32 = 0x1B;
const KEY_F4: u32 = 0x73;
const KEY_F8: u32 = 0x77;
const KEY_F12: u32 = 0x7B;

fn press(ctrl: bool, alt: bool, shift: bool, win: bool, key: u32) -> Shortcut {
    Shortcut {
        ctrl,
        alt,
        shift,
        win,
        key,
    }
}

fn ctrl_alt_z() -> Shortcut {
    press(true, true, false, false, KEY_Z)
}

// US-018 – « conflit Wouzz » : Ctrl + Maj + S pour le zoom : déjà pris par Projecteur
#[test]
fn ctrl_shift_s_for_the_zoom_is_taken_by_the_spotlight() {
    let table = ShortcutMap::default();
    let error = table
        .with(ShortcutAction::Zoom, press(true, false, true, false, 0x53))
        .unwrap_err();
    assert_eq!(error, ShortcutError::TakenBy(ShortcutAction::Spotlight));
    assert_eq!(
        error.message(),
        "Ce raccourci est déjà pris par « Projecteur »."
    );
    assert_eq!(
        table.get(ShortcutAction::Zoom),
        ShortcutAction::Zoom.origin()
    );
}

// US-018 – « combinaisons réservées » : Win + L, Alt + Tab, Ctrl + Alt + Suppr, F12 seule, et d'autres
#[test]
fn windows_reserved_combinations_are_refused_with_their_own_message() {
    let reserved = [
        press(false, false, false, true, KEY_L),
        press(false, true, false, false, KEY_TAB),
        press(true, true, false, false, KEY_DELETE),
        press(false, false, false, false, KEY_F12),
        press(false, true, false, false, KEY_F4),
        press(true, false, false, false, KEY_ESCAPE),
        press(false, false, false, true, 0x44), // Win + D
        press(false, false, false, true, 0x45), // Win + E
        press(false, false, false, true, 0x52), // Win + R
    ];
    for shortcut in reserved {
        let table = ShortcutMap::default();
        assert_eq!(
            table.with(ShortcutAction::Zoom, shortcut),
            Err(ShortcutError::ReservedByWindows),
            "{shortcut:?}"
        );
    }
    assert_eq!(
        ShortcutError::ReservedByWindows.message(),
        "Ce raccourci est réservé par Windows."
    );
}

// US-018 – une combinaison voisine d'une réservée reste acceptée
#[test]
fn neighbours_of_reserved_combinations_stay_accepted() {
    for shortcut in [
        press(true, false, false, false, KEY_F4),
        press(false, false, false, false, KEY_F8),
        press(true, true, false, false, KEY_L),
    ] {
        assert!(
            ShortcutMap::default()
                .with(ShortcutAction::Zoom, shortcut)
                .is_ok()
        );
    }
}

// US-018 – « rétablir » : Ctrl + Maj + G revient, plus rien n'est à écrire
#[test]
fn restoring_brings_the_origin_back() {
    let changed = ShortcutMap::default()
        .with(ShortcutAction::Zoom, ctrl_alt_z())
        .unwrap();
    let restored = changed.restore(ShortcutAction::Zoom).unwrap();
    assert_eq!(restored.get(ShortcutAction::Zoom).label(), "Ctrl + Maj + G");
    assert!(restored.is_default());
}

// US-018 – « rétablir » sans effet quand l'action est déjà à l'origine
#[test]
fn restoring_an_action_already_at_its_origin_changes_nothing() {
    let table = ShortcutMap::default();
    assert_eq!(table.restore(ShortcutAction::Zoom), Ok(table.clone()));
}

// US-018 – « rétablir en conflit » : l'origine du zoom est prise par le projecteur : message, actuel gardé
#[test]
fn restoring_onto_a_shortcut_taken_by_another_action_is_refused() {
    let zoom_origin = ShortcutAction::Zoom.origin();
    assert_eq!(zoom_origin.key, KEY_G);
    let table = ShortcutMap::default()
        .with(ShortcutAction::Zoom, ctrl_alt_z())
        .unwrap()
        .with(ShortcutAction::Spotlight, zoom_origin)
        .unwrap();

    let error = table.restore(ShortcutAction::Zoom).unwrap_err();

    assert_eq!(error, ShortcutError::TakenBy(ShortcutAction::Spotlight));
    assert_eq!(table.get(ShortcutAction::Zoom), ctrl_alt_z());
    assert_eq!(table.get(ShortcutAction::Spotlight), zoom_origin);
}
