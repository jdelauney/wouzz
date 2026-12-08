// Écoute de la souris (et du clavier, avec l'affichage des touches et le raccourci Ctrl + Maj + R) : Wouzz voit chaque clic,
// quelle que soit l'application, sans jamais le retenir. Rien n'est enregistré ni journalisé.

use std::time::Instant;

// Types que `overlay` utilise : réexportés ici pour qu'il ne touche pas aux fichiers internes.
pub use domain::field_state::{Confirmation, FocusConfirmation, FocusStamp, SharedFieldState};
pub use domain::key_display_rules::TypingEdit;
pub use domain::typing_option::TypingOption;

pub mod domain {
    pub mod field_state;
    mod held_shortcut;
    pub mod key_display_rules;
    pub mod reserved_shortcuts;
    pub mod shortcut;
    pub mod shortcut_action;
    pub mod typing_option;
}

pub mod infrastructure {
    pub mod focus_watcher;
    pub mod hook_thread;
    pub mod hotkey;
    mod hotkey_table;
    pub mod keyboard_hook;
    pub mod keyboard_layout;
    pub mod mouse_hook;
}

/// Bouton dont l'appui compte : la molette et les autres boutons sont ignorés.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickButton {
    Left,
    Right,
}

/// Un appui du bouton gauche ou droit, tel que le voit le hook souris.
#[derive(Clone, Copy, Debug)]
pub struct ClickEvent {
    pub button: ClickButton,
    /// Position en pixels physiques de l'écran virtuel (tous écrans).
    pub x: i32,
    pub y: i32,
    /// Instant de l'appui : sert à l'animation de l'onde.
    pub at: Instant,
}

/// Ce que le hook clavier envoie au calque, déjà décidé par les règles de l'affichage des touches.
/// Pas de `Debug` : une touche ne doit jamais pouvoir finir dans un journal.
#[derive(Clone)]
pub enum KeyEvent {
    /// Un raccourci ou une touche spéciale à montrer, tel « Ctrl + T » : seul le texte sort du hook.
    Shortcut {
        text: String,
        /// Instant de l'appui : sert à la durée d'affichage.
        at: Instant,
    },
    /// Une modification du texte tapé (option « Afficher aussi la frappe »). Elle attend, côté
    /// calque, que le champ soit confirmé ordinaire après l'appui (`stamp`) avant de s'afficher.
    Typing {
        edit: TypingEdit,
        stamp: FocusStamp,
        at: Instant,
    },
}
