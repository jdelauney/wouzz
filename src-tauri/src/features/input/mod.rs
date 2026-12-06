// Écoute de la souris (et du clavier, avec l'affichage des touches) : Wouzz voit chaque clic,
// quelle que soit l'application, sans jamais le retenir. Rien n'est enregistré ni journalisé.

use std::time::Instant;

pub mod infrastructure {
    pub mod mouse_hook;
}

/// Un appui du bouton gauche, tel que le voit le hook souris.
#[derive(Clone, Copy, Debug)]
pub struct ClickEvent {
    /// Position en pixels physiques de l'écran virtuel (tous écrans).
    pub x: i32,
    pub y: i32,
    /// Instant de l'appui : sert à l'animation de l'onde.
    pub at: Instant,
}
