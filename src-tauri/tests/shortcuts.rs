// US-018 (@integration) : les raccourcis réglables. Combinaisons acceptées et refusées, libellé,
// une action = un raccourci, et lecture sans confiance du champ `shortcuts` de `settings.json`
// (un raccourci abîmé ne fait perdre que lui). Aucune touche n'est posée dans Windows ici.

mod common;

use common::TempFolder;
use wouzz_lib::features::input::domain::shortcut::{
    Shortcut, ShortcutAction, ShortcutError, ShortcutMap,
};

const KEY_Z: u32 = 0x5A;
const KEY_F2: u32 = 0x71;
const KEY_F8: u32 = 0x77;
const KEY_ESCAPE: u32 = 0x1B;
const KEY_ENTER: u32 = 0x0D;
const KEY_TAB: u32 = 0x09;
const KEY_DELETE: u32 = 0x2E;

fn press(ctrl: bool, alt: bool, shift: bool, win: bool, key: u32) -> Shortcut {
    Shortcut {
        ctrl,
        alt,
        shift,
        win,
        key,
    }
}

fn zoom_with(shortcut: Shortcut) -> Result<ShortcutMap, ShortcutError> {
    ShortcutMap::default().with(ShortcutAction::Zoom, shortcut)
}

// US-018 – combinaisons acceptées : F8 seule, Ctrl + Alt + Z, Ctrl + Maj + F2
#[test]
fn accepted_combinations() {
    let accepted = [
        press(false, false, false, false, KEY_F8),
        press(true, true, false, false, KEY_Z),
        press(true, false, true, false, KEY_F2),
        press(false, true, false, false, 0x31),
    ];
    for shortcut in accepted {
        let table = zoom_with(shortcut).unwrap_or_else(|why| panic!("{shortcut:?} : {why:?}"));
        assert_eq!(table.get(ShortcutAction::Zoom), shortcut);
    }
}

// US-018 – combinaisons refusées : Z seul, Maj + Z, Échap, Entrée (et Tab, Suppr, touche F1 seule)
#[test]
fn refused_combinations_keep_the_previous_shortcut() {
    let refused = [
        (
            press(false, false, false, false, KEY_Z),
            ShortcutError::NeedsCtrlOrAlt,
        ),
        (
            press(false, false, true, false, KEY_Z),
            ShortcutError::NeedsCtrlOrAlt,
        ),
        (
            press(false, false, false, true, KEY_Z),
            ShortcutError::NeedsCtrlOrAlt,
        ),
        (
            press(false, false, false, false, 0x70),
            ShortcutError::NeedsCtrlOrAlt,
        ),
        (
            press(false, false, true, false, KEY_F8),
            ShortcutError::NeedsCtrlOrAlt,
        ),
        (
            press(false, false, false, false, KEY_ESCAPE),
            ShortcutError::KeyNotAllowed,
        ),
        (
            press(true, false, false, false, KEY_ENTER),
            ShortcutError::KeyNotAllowed,
        ),
        (
            press(true, false, false, false, KEY_TAB),
            ShortcutError::KeyNotAllowed,
        ),
        (
            press(true, false, false, false, KEY_DELETE),
            ShortcutError::KeyNotAllowed,
        ),
        (
            press(true, false, false, false, 0),
            ShortcutError::KeyNotAllowed,
        ),
    ];
    let table = ShortcutMap::default();
    for (shortcut, expected) in refused {
        assert_eq!(
            table.with(ShortcutAction::Zoom, shortcut),
            Err(expected),
            "{shortcut:?}"
        );
    }
    assert_eq!(
        table.get(ShortcutAction::Zoom),
        ShortcutAction::Zoom.origin()
    );
}

// US-018 – le message du refus est en clair
#[test]
fn refusal_messages_are_plain_french() {
    assert_eq!(
        ShortcutError::NeedsCtrlOrAlt.message(),
        "Ajoutez Ctrl ou Alt à cette touche."
    );
    assert!(ShortcutError::KeyNotAllowed.message().contains("touche"));
}

// US-018 – libellé : « Ctrl + Alt + Z », « F8 », « Ctrl + Maj + F2 », origine « Ctrl + Maj + G »
#[test]
fn labels_list_modifiers_then_the_key() {
    assert_eq!(
        press(true, true, false, false, KEY_Z).label(),
        "Ctrl + Alt + Z"
    );
    assert_eq!(press(false, false, false, false, KEY_F8).label(), "F8");
    assert_eq!(
        press(true, false, true, false, KEY_F2).label(),
        "Ctrl + Maj + F2"
    );
    assert_eq!(
        press(true, true, true, true, 0x37).label(),
        "Ctrl + Alt + Maj + Win + 7"
    );
    assert_eq!(ShortcutAction::Zoom.origin().label(), "Ctrl + Maj + G");
    assert_eq!(ShortcutAction::Record.origin().label(), "Ctrl + Maj + R");
}

// US-018 – un raccourci pour une seule action : celui d'une autre action est refusé, nommée
#[test]
fn a_shortcut_is_given_to_one_action_only() {
    let table = ShortcutMap::default();
    let spotlight = ShortcutAction::Spotlight.origin();
    assert_eq!(
        table.with(ShortcutAction::Zoom, spotlight),
        Err(ShortcutError::TakenBy(ShortcutAction::Spotlight))
    );
    assert_eq!(
        ShortcutError::TakenBy(ShortcutAction::Spotlight).message(),
        "Ce raccourci est déjà pris par « Projecteur »."
    );
}

// US-018 – « Ctrl + Maj + R pressé pendant la capture » : déjà pris par « Enregistrer ou arrêter »
#[test]
fn the_recording_shortcut_pressed_for_another_action_names_the_recording() {
    let record = ShortcutAction::Record.origin();
    assert_eq!(
        ShortcutMap::default().with(ShortcutAction::Zoom, record),
        Err(ShortcutError::TakenBy(ShortcutAction::Record))
    );
}

// US-018 – attribué, gardé dans le fichier, relu au lancement ; seul ce qui change est écrit
#[test]
fn an_assigned_shortcut_survives_a_relaunch_and_only_changes_are_written() {
    let folder = TempFolder::new();
    let service = folder.service();
    assert!(!folder.file().exists());
    let ctrl_alt_z = press(true, true, false, false, KEY_Z);
    let table = service
        .shortcuts()
        .with(ShortcutAction::Zoom, ctrl_alt_z)
        .unwrap();

    service.save_shortcuts(table).expect("écriture");

    let relaunched = folder.service().shortcuts();
    assert_eq!(relaunched.get(ShortcutAction::Zoom), ctrl_alt_z);
    assert_eq!(
        relaunched.get(ShortcutAction::Record),
        ShortcutAction::Record.origin()
    );
    let text = std::fs::read_to_string(folder.file()).unwrap();
    assert!(text.contains("\"zoom\""));
    assert!(!text.contains("\"record\""));
}

// US-018 – retour à l'origine : plus rien d'écrit pour l'action
#[test]
fn going_back_to_the_origin_leaves_nothing_in_the_file() {
    let folder = TempFolder::new();
    let service = folder.service();
    let changed = service
        .shortcuts()
        .with(ShortcutAction::Zoom, press(true, true, false, false, KEY_Z))
        .unwrap();
    let reset = changed
        .with(ShortcutAction::Zoom, ShortcutAction::Zoom.origin())
        .unwrap();
    service.save_shortcuts(reset).expect("écriture");

    assert!(
        !std::fs::read_to_string(folder.file())
            .unwrap()
            .contains("shortcuts")
    );
}

fn settings_with(shortcuts: &str) -> Vec<u8> {
    format!(
        r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","shortcuts":{shortcuts}}}"#
    )
    .into_bytes()
}

// US-018 – lecture sans confiance : un raccourci abîmé redonne l'origine pour cette action seule
#[test]
fn a_damaged_shortcut_loses_only_itself() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{
            "zoom": {"ctrl": true, "key": "Z"},
            "spotlight": {"ctrl": true, "alt": true, "key": 81},
            "annotate": {"key": 90},
            "record": {"ctrl": true, "key": 27},
            "inconnue": {"ctrl": true, "key": 65}
        }"#,
    ));

    let service = folder.service();
    let table = service.shortcuts();

    assert_eq!(
        table.get(ShortcutAction::Zoom),
        ShortcutAction::Zoom.origin()
    );
    assert_eq!(
        table.get(ShortcutAction::Annotate),
        ShortcutAction::Annotate.origin()
    );
    assert_eq!(
        table.get(ShortcutAction::Record),
        ShortcutAction::Record.origin()
    );
    assert_eq!(
        table.get(ShortcutAction::Spotlight),
        press(true, true, false, false, 0x51)
    );
    // Le reste du fichier est lu : ce n'est pas un fichier abîmé.
    assert!(!service.is_onboarding_needed());
    assert!(!service.take_damage_to_report());
}

// US-018 – lecture sans confiance : un champ qui n'est pas une table, ou deux actions sur le même raccourci
#[test]
fn a_shortcuts_field_of_the_wrong_shape_or_with_duplicates_gives_the_origins() {
    for field in ["42", "[]", "\"Ctrl\"", "null"] {
        let folder = TempFolder::new();
        folder.write_raw(&settings_with(field));
        let service = folder.service();
        assert_eq!(service.shortcuts(), ShortcutMap::default(), "{field}");
        assert!(!service.is_onboarding_needed(), "{field}");
    }

    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"zoom": {"ctrl": true, "shift": true, "key": 83}}"#,
    ));
    // Ctrl + Maj + S est celui du projecteur : le zoom garde le sien.
    assert_eq!(
        folder.service().shortcuts().get(ShortcutAction::Zoom),
        ShortcutAction::Zoom.origin()
    );
}

// US-018 – deux actions qui échangent leurs raccourcis (Enregistrer prend Ctrl + Maj + G, le zoom prend
// Ctrl + Maj + R) : retrouvées à la relance, quel que soit l'ordre des entrées du fichier
#[test]
fn a_swap_of_shortcuts_between_two_actions_survives_a_relaunch() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"zoom": {"ctrl": true, "shift": true, "key": 82}, "record": {"ctrl": true, "shift": true, "key": 71}}"#,
    ));
    let table = folder.service().shortcuts();
    assert_eq!(table.get(ShortcutAction::Record).label(), "Ctrl + Maj + G");
    assert_eq!(table.get(ShortcutAction::Zoom).label(), "Ctrl + Maj + R");
}

// T74 – « Bulle caméra » : avant le prompteur, Ctrl + Maj + C d'origine, conflit refusé en la nommant
#[test]
fn the_camera_bubble_action_is_on_ctrl_shift_c_and_protected_by_the_conflict_rule() {
    assert_eq!(
        ShortcutAction::ALL.iter().rev().nth(1),
        Some(&ShortcutAction::BubbleToggle)
    );
    assert_eq!(ShortcutAction::BubbleToggle.title(), "Bulle caméra");
    assert_eq!(
        ShortcutAction::BubbleToggle.origin().label(),
        "Ctrl + Maj + C"
    );
    // Aucune autre action n'a Ctrl + Maj + C d'origine.
    for other in ShortcutAction::ALL {
        assert!(
            other == ShortcutAction::BubbleToggle
                || other.origin() != ShortcutAction::BubbleToggle.origin()
        );
    }
    assert_eq!(
        ShortcutMap::default().with(ShortcutAction::Zoom, ShortcutAction::BubbleToggle.origin()),
        Err(ShortcutError::TakenBy(ShortcutAction::BubbleToggle))
    );
}

// T74 – un fichier d'avant l'action reçoit le raccourci d'origine, et garde les autres choix
#[test]
fn an_old_file_without_the_camera_bubble_action_gives_it_the_origin() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"zoom": {"ctrl": true, "alt": true, "key": 90}}"#,
    ));
    let table = folder.service().shortcuts();
    assert_eq!(
        table.get(ShortcutAction::BubbleToggle),
        ShortcutAction::BubbleToggle.origin()
    );
    assert_eq!(
        table.get(ShortcutAction::Zoom),
        press(true, true, false, false, KEY_Z)
    );
}

// US-018 – un fichier d'avant les raccourcis : les raccourcis d'origine
#[test]
fn a_file_without_shortcuts_gives_the_origins() {
    let folder = TempFolder::new();
    folder.write_raw(br#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel"}"#);
    for action in ShortcutAction::ALL {
        assert_eq!(folder.service().shortcuts().get(action), action.origin());
    }
}
