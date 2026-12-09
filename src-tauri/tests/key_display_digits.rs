// US-018 (@integration) : un chiffre de la rangée du haut, avec Ctrl ou Alt, s'écrit avec son chiffre,
// quelle que soit la disposition du clavier (sur AZERTY, la touche « 0 » produit « à »). Les règles
// passent par le domaine seul (pas de Windows), comme `password_masking.rs`.

use wouzz_lib::features::input::domain::field_state::FieldState;
use wouzz_lib::features::input::domain::key_display_rules::{
    KeyDecision, KeyDisplayRules, KeyPress, Modifiers,
};

const VK_0: u32 = 0x30;

fn modifiers(ctrl: bool, alt: bool, shift: bool) -> Modifiers {
    Modifiers {
        ctrl,
        alt,
        shift,
        win: false,
    }
}

/// Décision des règles pour une touche pressée dans un champ ordinaire, avec le caractère de la disposition.
fn decide(virtual_key: u32, modifiers: Modifiers, character: Option<char>) -> KeyDecision {
    KeyDisplayRules::decide(&KeyPress {
        virtual_key,
        modifiers,
        character,
        field: FieldState::NotPassword,
    })
}

// US-018 – Ctrl + Maj + 0 sur AZERTY (« à ») s'affiche « Ctrl + Maj + 0 », comme sur QWERTY
#[test]
fn top_row_digit_with_ctrl_and_shift_is_shown_as_its_digit() {
    for digit in 0..=9u32 {
        let shown = decide(VK_0 + digit, modifiers(true, false, true), Some('à'));
        let expected = format!("Ctrl + Maj + {digit}");
        assert!(shown == KeyDecision::Show(expected), "chiffre {digit}");
    }
}

// US-018 – Alt + 4 (la touche donne « ' » sur AZERTY) s'affiche « Alt + 4 »
#[test]
fn top_row_digit_with_alt_is_shown_as_its_digit() {
    let shown = decide(0x34, modifiers(false, true, false), Some('\''));
    assert!(shown == KeyDecision::Show("Alt + 4".to_string()));
}

// Sans Ctrl ni Alt, un chiffre ne s'affiche pas : la règle d'origine reste
#[test]
fn a_digit_without_ctrl_or_alt_is_not_shown() {
    let shown = decide(VK_0, modifiers(false, false, true), Some('à'));
    assert!(shown == KeyDecision::Nothing);
}
