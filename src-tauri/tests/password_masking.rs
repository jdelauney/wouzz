// US-003 critère 2 (@securite) : rien ne s'affiche dans un champ de mot de passe, ni dans un champ
// dont le type ne se lit pas. Les tests passent par le domaine seul (pas de Windows) ; le suivi du
// focus est remplacé par une doublure de `FocusProbe`. Aucun `Debug` sur les touches : on compare
// avec `==`, jamais avec `assert_eq!`.

use wouzz_lib::features::input::domain::field_state::{FieldState, FocusProbe, SharedFieldState};
use wouzz_lib::features::input::domain::key_display_rules::{
    KeyDecision, KeyDisplayRules, KeyPress, Modifiers,
};

const VK_RETURN: u32 = 0x0D;
const VK_A: u32 = 0x41;
const VK_V: u32 = 0x56;
/// Lettres de « Soleil-2026 » tapées au clavier, avec le tiret (VK_OEM_6) et les chiffres.
const TYPED_SECRET: [u32; 11] = [
    0x53, 0x4F, 0x4C, 0x45, 0x49, 0x4C, 0xDD, 0x32, 0x30, 0x32, 0x36,
];

/// Doublure : le champ actif est toujours dans l'état donné.
struct FixedField(FieldState);

impl FocusProbe for FixedField {
    fn field_state(&self) -> FieldState {
        self.0
    }
}

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::default()
    }
}

/// Décision des règles pour une touche pressée, dans le champ que dit la sonde.
fn decide(probe: &dyn FocusProbe, virtual_key: u32, modifiers: Modifiers) -> KeyDecision {
    let character = char::from_u32(virtual_key);
    KeyDisplayRules::decide(&KeyPress {
        virtual_key,
        modifiers,
        character,
        field: probe.field_state(),
    })
}

fn is_nothing(decision: &KeyDecision) -> bool {
    *decision == KeyDecision::Nothing
}

#[test]
fn password_typed_in_password_field_shows_nothing() {
    let field = FixedField(FieldState::Password);
    for key in TYPED_SECRET {
        assert!(is_nothing(&decide(&field, key, Modifiers::default())));
    }
}

#[test]
fn shortcut_in_password_field_is_not_shown_either() {
    let field = FixedField(FieldState::Password);
    assert!(is_nothing(&decide(&field, VK_V, ctrl())));
    assert!(is_nothing(&decide(&field, VK_RETURN, Modifiers::default())));
}

#[test]
fn shortcuts_show_again_after_leaving_password_field() {
    let focus = SharedFieldState::new();
    focus.set(FieldState::Password);
    assert!(is_nothing(&decide(&focus, VK_A, ctrl())));

    focus.set(FieldState::NotPassword);
    assert!(decide(&focus, VK_A, ctrl()) == KeyDecision::Show("Ctrl + A".to_string()));
}

#[test]
fn unknown_field_type_shows_nothing() {
    let field = FixedField(FieldState::Unknown);
    assert!(is_nothing(&decide(&field, VK_A, ctrl())));
    assert!(is_nothing(&decide(&field, VK_RETURN, Modifiers::default())));
}

#[test]
fn field_state_is_unknown_until_the_watcher_confirms_it() {
    let focus = SharedFieldState::new();
    assert!(focus.field_state() == FieldState::Unknown);
    assert!(is_nothing(&decide(&focus, VK_A, ctrl())));
}
