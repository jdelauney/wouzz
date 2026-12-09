// US-032 (@integration) : les raccourcis de la bulle sur le pavé numérique (Ctrl + Alt + Pavé 7, 9, 1, 3, 0), leurs
// noms en français, et la reprise des anciennes origines (Ctrl + Maj + 1 à 4 et 0, puis Ctrl + Maj + Début, Page préc.,
// Fin, Page suiv., Inser) lues comme la nouvelle. Un choix personnel d'une autre combinaison est gardé au relancement.

mod common;

use common::TempFolder;
use wouzz_lib::features::input::domain::key_display_rules::{Modifiers, is_wouzz_shortcut};
use wouzz_lib::features::input::domain::shortcut::{Shortcut, ShortcutAction, ShortcutError};
use wouzz_lib::features::overlay::AnnotationsState;
use wouzz_lib::features::overlay::domain::shape_keys::shape_key_code;

const KEY_PRIOR: u32 = 0x21;
const KEY_NEXT: u32 = 0x22;
const KEY_END: u32 = 0x23;
const KEY_HOME: u32 = 0x24;
const KEY_INSERT: u32 = 0x2D;
const KEY_DELETE: u32 = 0x2E;
const KEY_NUMPAD0: u32 = 0x60;
const KEY_NUMPAD7: u32 = 0x67;
const KEY_NUMPAD9: u32 = 0x69;
const KEY_D: u32 = 0x44;

const BUBBLE_ACTIONS: [ShortcutAction; 5] = [
    ShortcutAction::BubbleTopLeft,
    ShortcutAction::BubbleTopRight,
    ShortcutAction::BubbleBottomLeft,
    ShortcutAction::BubbleBottomRight,
    ShortcutAction::BubbleFullscreen,
];

fn ctrl_shift(key: u32) -> Shortcut {
    Shortcut {
        ctrl: true,
        alt: false,
        shift: true,
        win: false,
        key,
    }
}

fn ctrl_alt(key: u32) -> Shortcut {
    Shortcut {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key,
    }
}

fn settings_with(shortcuts: &str) -> Vec<u8> {
    format!(
        r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","shortcuts":{shortcuts}}}"#
    )
    .into_bytes()
}

// T67/T68 – origines : Ctrl + Alt + Pavé 7, 9, 1, 3 pour les coins, Pavé 0 pour le plein écran
#[test]
fn bubble_origins_are_the_numpad_keys_with_ctrl_and_alt() {
    let labels: Vec<String> = BUBBLE_ACTIONS
        .iter()
        .map(|action| action.origin().label())
        .collect();
    assert_eq!(
        labels,
        [
            "Ctrl + Alt + Pavé 7",
            "Ctrl + Alt + Pavé 9",
            "Ctrl + Alt + Pavé 1",
            "Ctrl + Alt + Pavé 3",
            "Ctrl + Alt + Pavé 0",
        ]
    );
}

// Les touches de navigation sont admises avec Ctrl ou Alt ; seules, elles sont refusées comme les autres.
#[test]
fn navigation_keys_are_accepted_with_ctrl_or_alt_only() {
    for key in [KEY_HOME, KEY_END, KEY_PRIOR, KEY_NEXT, KEY_INSERT] {
        assert_eq!(ctrl_shift(key).checked(), Ok(ctrl_shift(key)), "{key:#x}");
        let alone = Shortcut {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
            key,
        };
        assert_eq!(
            alone.checked(),
            Err(ShortcutError::NeedsCtrlOrAlt),
            "{key:#x}"
        );
    }
    // Suppr reste refusée : la liste blanche n'a été élargie qu'aux touches de navigation et du pavé.
    assert_eq!(
        ctrl_shift(KEY_DELETE).checked(),
        Err(ShortcutError::KeyNotAllowed)
    );
}

// Les touches du pavé (0 à 9) sont admises avec Ctrl ou Alt ; seules, elles sont refusées.
#[test]
fn numpad_keys_are_accepted_with_ctrl_or_alt_only() {
    for key in KEY_NUMPAD0..=KEY_NUMPAD9 {
        assert_eq!(ctrl_alt(key).checked(), Ok(ctrl_alt(key)), "{key:#x}");
        let alone = Shortcut {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
            key,
        };
        assert_eq!(
            alone.checked(),
            Err(ShortcutError::NeedsCtrlOrAlt),
            "{key:#x}"
        );
    }
}

// Noms affichés en français, dans les libellés comme dans les messages.
#[test]
fn navigation_and_numpad_keys_have_french_names() {
    let alt_page = Shortcut {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key: KEY_PRIOR,
    };
    assert_eq!(alt_page.label(), "Ctrl + Alt + Page préc.");
    assert_eq!(ctrl_shift(KEY_END).label(), "Ctrl + Maj + Fin");
    assert_eq!(ctrl_shift(KEY_INSERT).label(), "Ctrl + Maj + Inser");
    assert_eq!(ctrl_alt(KEY_NUMPAD7).label(), "Ctrl + Alt + Pavé 7");
    assert_eq!(ctrl_alt(KEY_NUMPAD0).label(), "Ctrl + Alt + Pavé 0");
}

// Migration : l'ancienne origine d'une bulle (Ctrl + Maj + 1 à 4, 0) est remplacée par la nouvelle au chargement,
// et le fichier ne garde plus rien pour elles : le conflit avec les chiffres des formes disparaît.
#[test]
fn the_previous_origin_of_a_bubble_action_is_read_as_the_new_origin() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"bubble_top_left":{"ctrl":true,"shift":true,"key":49},"bubble_top_right":{"ctrl":true,"shift":true,"key":50},"bubble_bottom_left":{"ctrl":true,"shift":true,"key":51},"bubble_bottom_right":{"ctrl":true,"shift":true,"key":52},"bubble_fullscreen":{"ctrl":true,"shift":true,"key":48}}"#,
    ));
    let table = folder.service().shortcuts();
    for action in BUBBLE_ACTIONS {
        assert_eq!(table.get(action), action.origin(), "{action:?}");
    }
    assert!(table.is_default());
}

// Migration : l'origine précédente de la bulle sur les touches de navigation (Ctrl + Maj + Début, Page préc., Fin,
// Page suiv., Inser) est elle aussi remplacée par la nouvelle origine.
#[test]
fn the_navigation_origin_of_a_bubble_action_is_read_as_the_new_origin() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"bubble_top_left":{"ctrl":true,"shift":true,"key":36},"bubble_top_right":{"ctrl":true,"shift":true,"key":33},"bubble_bottom_left":{"ctrl":true,"shift":true,"key":35},"bubble_bottom_right":{"ctrl":true,"shift":true,"key":34},"bubble_fullscreen":{"ctrl":true,"shift":true,"key":45}}"#,
    ));
    let table = folder.service().shortcuts();
    for action in BUBBLE_ACTIONS {
        assert_eq!(table.get(action), action.origin(), "{action:?}");
    }
    assert!(table.is_default());
}

// Une ancienne origine d'une action qui n'est pas une bulle reste un choix (rien à migrer pour elle).
#[test]
fn an_old_bubble_origin_given_to_another_action_is_still_a_choice() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"zoom":{"ctrl":true,"shift":true,"key":49}}"#,
    ));
    assert_eq!(
        folder.service().shortcuts().get(ShortcutAction::Zoom),
        ctrl_shift(0x31)
    );
}

// Crochet clavier : pendant le maintien d'Annoter, Début du pavé (Maj + pavé 7 : code de balayage 0x47) est
// retenu comme chiffre du dessin ; hors maintien il passe à l'application, donc à RegisterHotKey.
#[test]
fn numpad_navigation_keys_are_kept_only_while_annotating() {
    let state = AnnotationsState::default();
    let numpad_home = shape_key_code(KEY_HOME, 0x47, 0);
    assert!(
        !state.keep_shape_key(numpad_home, true),
        "hors maintien : passe"
    );
    assert!(!state.keep_shape_key(numpad_home, false));
    state.set_holding(true);
    assert!(state.keep_shape_key(numpad_home, true), "maintien : retenu");
    assert!(state.keep_shape_key(numpad_home, false));
}

// La vraie touche Début (drapeau étendu, LLKHF_EXTENDED = 0x01) n'est jamais prise pour une touche du pavé.
#[test]
fn the_real_home_key_is_never_converted_to_a_numpad_digit() {
    assert_eq!(shape_key_code(KEY_HOME, 0x47, 0x01), KEY_HOME);
}

// Hors maintien, Ctrl + Alt + Pavé 7 n'est jamais retenu par le crochet : RegisterHotKey le reçoit.
#[test]
fn the_numpad_bubble_shortcut_passes_the_hook_outside_the_hold() {
    let state = AnnotationsState::default();
    assert!(!state.keep_shape_key(KEY_NUMPAD7, true));
    assert!(!state.keep_shape_key(KEY_NUMPAD7, false));
}

// Le bandeau des touches cache les raccourcis de la bulle sur le pavé (table IN_FORCE : toutes les origines).
#[test]
fn the_numpad_bubble_shortcuts_are_hidden_from_the_keys_banner() {
    let modifiers = Modifiers {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
    };
    let assigned: Vec<Shortcut> = ShortcutAction::ALL
        .into_iter()
        .map(ShortcutAction::origin)
        .collect();
    for key in [KEY_NUMPAD7, KEY_NUMPAD9, 0x61, KEY_NUMPAD0] {
        assert!(
            is_wouzz_shortcut(modifiers, key, assigned.clone()),
            "{key:#x}"
        );
    }
    // Ctrl + Alt + Pavé 4 n'est pas un raccourci de Wouzz : il reste affiché.
    assert!(!is_wouzz_shortcut(modifiers, 0x64, assigned));
}

// Un faux relâchement de Maj (pavé, NumLock allumé) ne termine pas le maintien du dessin : le Maj n'est plus exigé
// pendant la grâce qui suit l'appui du pavé ; le raccourci reprend son Maj après.
#[test]
fn a_fake_shift_release_during_the_hold_is_not_required_for_a_moment() {
    let state = AnnotationsState::default();
    state.set_hold_shortcut(ctrl_shift(KEY_D));
    assert!(state.hold_shortcut().shift);
    state.grant_keypad_shift_grace(true);
    assert!(
        !state.hold_shortcut().shift,
        "grâce : le Maj n'est pas exigé"
    );
    assert!(state.hold_shortcut().ctrl && state.hold_shortcut().key == KEY_D);
}

// Choix personnel gardé : une autre combinaison choisie pour une bulle reste en place au relancement,
// et l'ancienne origine d'une autre bulle (Ctrl + Maj + 2) passe à la nouvelle.
#[test]
fn a_personal_choice_for_a_bubble_action_is_kept_on_reload() {
    let folder = TempFolder::new();
    folder.write_raw(&settings_with(
        r#"{"bubble_top_left":{"ctrl":true,"alt":true,"key":49},"bubble_bottom_left":{"ctrl":true,"shift":true,"key":53},"bubble_top_right":{"ctrl":true,"shift":true,"key":50}}"#,
    ));
    let table = folder.service().shortcuts();
    assert_eq!(
        table.get(ShortcutAction::BubbleTopLeft),
        Shortcut {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: 0x31,
        }
    );
    assert_eq!(
        table.get(ShortcutAction::BubbleBottomLeft),
        ctrl_shift(0x35)
    );
    assert_eq!(
        table.get(ShortcutAction::BubbleTopRight),
        ShortcutAction::BubbleTopRight.origin()
    );
}
