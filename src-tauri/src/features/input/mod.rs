// Écoute de la souris (et du clavier, avec l'affichage des touches) : Wouzz voit chaque clic,
// quelle que soit l'application, sans jamais le retenir. Rien n'est enregistré ni journalisé.

use std::time::Instant;

pub mod infrastructure {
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
