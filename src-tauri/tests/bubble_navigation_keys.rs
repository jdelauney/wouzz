// US-032 (@integration) : les raccourcis de la bulle sur les touches de navigation du pavé (Début, Page préc.,
// Fin, Page suiv., Inser), leurs noms en français, et la reprise de l'ancienne origine (Ctrl + Maj + 1 à 4
// et 0) lue comme la nouvelle. Un choix personnel d'une autre combinaison est gardé au relancement.

mod common;

use common::TempFolder;
use wouzz_lib::features::input::domain::shortcut::{Shortcut, ShortcutAction, ShortcutError};
use wouzz_lib::features::overlay::AnnotationsState;
use wouzz_lib::features::overlay::domain::shape_keys::shape_key_code;

const KEY_PRIOR: u32 = 0x21;
const KEY_NEXT: u32 = 0x22;
const KEY_END: u32 = 0x23;
const KEY_HOME: u32 = 0x24;
const KEY_INSERT: u32 = 0x2D;
const KEY_DELETE: u32 = 0x2E;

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

fn settings_with(shortcuts: &str) -> Vec<u8> {
    format!(
        r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","shortcuts":{shortcuts}}}"#
    )
    .into_bytes()
}

// T67/T68 – origines : Début, Page préc., Fin, Page suiv. pour les coins, Inser pour le plein écran
#[test]
fn bubble_origins_are_the_navigation_keys_of_the_numpad() {
    let labels: Vec<String> = BUBBLE_ACTIONS
        .iter()
        .map(|action| action.origin().label())
        .collect();
    assert_eq!(
        labels,
        [
            "Ctrl + Maj + Début",
            "Ctrl + Maj + Page préc.",
            "Ctrl + Maj + Fin",
            "Ctrl + Maj + Page suiv.",
            "Ctrl + Maj + Inser",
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
    // Suppr reste refusée : la liste blanche n'a été élargie qu'aux cinq touches du pavé.
    assert_eq!(
        ctrl_shift(KEY_DELETE).checked(),
        Err(ShortcutError::KeyNotAllowed)
    );
}

// Noms affichés en français, dans les libellés comme dans les messages.
#[test]
fn navigation_keys_have_french_names() {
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
