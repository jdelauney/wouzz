// US-003 critère 2 (@securite) : rien ne s'affiche dans un champ de mot de passe, ni dans un champ
// dont le type ne se lit pas. Les tests passent par le domaine seul (pas de Windows) ; le suivi du
// focus est remplacé par une doublure de `FocusProbe`. Aucun `Debug` sur les touches : on compare
// avec `==`, jamais avec `assert_eq!`.

use std::thread;
use std::time::{Duration, Instant};

use wouzz_lib::features::input::domain::field_state::{FieldState, FocusProbe, SharedFieldState};
use wouzz_lib::features::input::domain::key_display_rules::{
    KeyDecision, KeyDisplayRules, KeyPress, Modifiers, TypingEdit, TypingPress,
};
use wouzz_lib::features::overlay::domain::keys_banner::KeysBanner;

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

// US-003-2 – Mot de passe tapé dans un champ de mot de passe : aucune touche ne s'affiche
#[test]
fn password_typed_in_password_field_shows_nothing() {
    let field = FixedField(FieldState::Password);
    for key in TYPED_SECRET {
        assert!(is_nothing(&decide(&field, key, Modifiers::default())));
    }
}

// US-003-2 – Raccourci pressé dans un champ de mot de passe : il ne s'affiche pas non plus
#[test]
fn shortcut_in_password_field_is_not_shown_either() {
    let field = FixedField(FieldState::Password);
    assert!(is_nothing(&decide(&field, VK_V, ctrl())));
    assert!(is_nothing(&decide(&field, VK_RETURN, Modifiers::default())));
}

// US-003-2 – Sortie du champ de mot de passe : les raccourcis s'affichent de nouveau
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

// Option « Afficher aussi la frappe » cochée (T9) : le texte tapé suit la même règle de sécurité,
// et attend en plus que le champ soit relu et confirmé ordinaire APRÈS la touche.

/// Décision des règles pour une lettre tapée avec l'option cochée, dans le champ que dit la sonde.
fn decide_typing(probe: &dyn FocusProbe, virtual_key: u32) -> Option<TypingEdit> {
    KeyDisplayRules::decide_typing(&TypingPress {
        virtual_key,
        modifiers: Modifiers::default(),
        typed: char::from_u32(virtual_key),
        field: probe.field_state(),
    })
}

/// Le suivi du focus a relu un champ et l'a confirmé dans l'état `state`.
fn confirm_read(focus: &SharedFieldState, state: FieldState) {
    focus.begin_read();
    focus.finish_read(state);
}

// US-003-2 – Option « Afficher aussi la frappe » cochée et champ de mot de passe : rien ne s'affiche
#[test]
fn typing_option_checked_in_password_field_shows_nothing() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::Password);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    for key in TYPED_SECRET {
        assert!(decide_typing(&focus, key).is_none());
    }
    assert!(focus.stamp().is_none());
    banner.confirm_typing(pressed_at + Duration::from_secs(1), &focus);
    assert!(
        banner
            .text_at(pressed_at + Duration::from_secs(1))
            .is_none()
    );
}

#[test]
fn typing_option_checked_with_unknown_field_shows_nothing() {
    let focus = SharedFieldState::new();
    assert!(decide_typing(&focus, VK_A).is_none());
    assert!(focus.stamp().is_none());
}

#[test]
fn typed_character_is_shown_once_the_field_is_read_after_the_key() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::NotPassword);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    let stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('S'), stamp, pressed_at);

    // Délai écoulé mais aucune relecture depuis la touche : on attend, rien ne s'affiche.
    let later = pressed_at + Duration::from_millis(400);
    banner.confirm_typing(later, &focus);
    assert!(banner.text_at(later).is_none());

    // Relecture commencée à appui + 160 ms, donc après le délai de confirmation (150 ms).
    thread::sleep(Duration::from_millis(160));
    confirm_read(&focus, FieldState::NotPassword);
    banner.confirm_typing(later, &focus);
    assert!(banner.text_at(later) == Some("S".to_string()));
}

#[test]
fn typed_character_is_discarded_when_focus_changes_before_confirmation() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::NotPassword);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    let stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('S'), stamp, pressed_at);

    // Le focus était déjà passé dans un mot de passe, l'événement arrive après la touche.
    focus.focus_changed();
    confirm_read(&focus, FieldState::Password);
    // Même si le champ redevient ordinaire ensuite, ce caractère est perdu (et toute l'attente).
    focus.focus_changed();
    confirm_read(&focus, FieldState::NotPassword);

    let later = pressed_at + Duration::from_millis(400);
    banner.confirm_typing(later, &focus);
    assert!(banner.text_at(later).is_none());
}

#[test]
fn rejected_typing_drops_the_whole_pending_text() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::NotPassword);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    let stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('S'), stamp, pressed_at);
    focus.focus_changed();
    confirm_read(&focus, FieldState::NotPassword);
    // Un caractère tapé APRÈS le changement, dans le nouveau champ, suit le premier dans la file :
    // il est jeté avec lui (toute l'attente part au premier refus).
    let new_stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('o'), new_stamp, pressed_at);

    let later = pressed_at + Duration::from_millis(400);
    banner.confirm_typing(later, &focus);
    confirm_read(&focus, FieldState::NotPassword);
    banner.confirm_typing(later, &focus);
    assert!(banner.text_at(later).is_none());
}

#[test]
fn typed_text_is_erased_about_two_seconds_after_the_last_key() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::NotPassword);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    let stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('T'), stamp, pressed_at);
    banner.show_typing(TypingEdit::Backspace, stamp, pressed_at);
    banner.show_typing(TypingEdit::Char('o'), stamp, pressed_at);
    // Relecture commencée à appui + 160 ms, donc après le délai de confirmation (150 ms).
    thread::sleep(Duration::from_millis(160));
    confirm_read(&focus, FieldState::NotPassword);

    let shown = pressed_at + Duration::from_millis(300);
    banner.confirm_typing(shown, &focus);
    assert!(banner.text_at(shown) == Some("o".to_string()));
    assert!(
        banner
            .text_at(pressed_at + Duration::from_millis(2100))
            .is_none()
    );
}

// Confirmation du texte tapé : une relecture ne confirme un caractère que si elle a COMMENCÉ au moins
// 150 ms après l'appui (une relecture plus proche peut avoir lu l'ancien champ).

#[test]
fn typed_character_is_not_shown_when_read_started_before_the_delay() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::NotPassword);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    let stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('S'), stamp, pressed_at);

    // Relecture commencée juste après l'appui, donc avant appui + 150 ms : elle ne confirme rien.
    confirm_read(&focus, FieldState::NotPassword);
    let later = pressed_at + Duration::from_millis(400);
    banner.confirm_typing(later, &focus);
    assert!(banner.text_at(later).is_none());
}

#[test]
fn typed_character_is_shown_when_read_started_after_the_delay() {
    let focus = SharedFieldState::new();
    confirm_read(&focus, FieldState::NotPassword);
    let mut banner = KeysBanner::default();
    let pressed_at = Instant::now();
    let stamp = focus.stamp().expect("champ ordinaire confirmé");
    banner.show_typing(TypingEdit::Char('S'), stamp, pressed_at);

    // Relecture commencée à appui + 160 ms, donc après le délai : elle confirme le caractère.
    thread::sleep(Duration::from_millis(160));
    confirm_read(&focus, FieldState::NotPassword);
    let later = pressed_at + Duration::from_millis(400);
    banner.confirm_typing(later, &focus);
    assert!(banner.text_at(later) == Some("S".to_string()));
}
