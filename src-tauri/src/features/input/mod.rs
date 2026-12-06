// Écoute de la souris (et du clavier, avec l'affichage des touches) : Wouzz voit chaque clic,
// quelle que soit l'application, sans jamais le retenir. Rien n'est enregistré ni journalisé.

use std::time::Instant;

pub mod domain {
    pub mod field_state;
    pub mod key_display_rules;
}

pub mod infrastructure {
    pub mod focus_watcher;
    pub mod hook_thread;
    pub mod keyboard_hook;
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

/// Un raccourci ou une touche spéciale à montrer, déjà décidé par les règles de l'affichage des
/// touches : le texte est la seule chose qui sort du hook clavier.
/// Pas de `Debug` : une touche ne doit jamais pouvoir finir dans un journal.
#[derive(Clone)]
pub struct KeyEvent {
    /// Texte du bandeau, par exemple « Ctrl + T ».
    pub text: String,
    /// Instant de l'appui : sert à la durée d'affichage.
    pub at: Instant,
}
