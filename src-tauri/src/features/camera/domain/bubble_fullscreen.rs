// Le plein écran de la bulle caméra (US-032) : la webcam couvre tout l'écran de la bulle, à l'écran et
// dans la vidéo. Valeurs et règles pures, en pixels physiques du bureau.
//
// Règles : seul un raccourci de coin en ramène (la bulle retrouve sa taille d'avant) ; le raccourci du
// plein écran, lui, n'y fait rien ; la place du plein écran n'est jamais gardée dans `settings.json`.

use super::bubble_placement::{BubblePlace, WorkArea};

/// Ce que la bulle est : à sa taille de bulle, ou en plein écran (avec la place qu'elle avait avant).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BubbleFullscreen {
    before: Option<BubblePlace>,
}

impl BubbleFullscreen {
    pub fn is_active(self) -> bool {
        self.before.is_some()
    }

    /// Passe en plein écran : `current` est la place de la bulle, gardée pour le retour. Déjà en plein
    /// écran, ne fait rien et rend `false` (Ctrl + Maj + 0 sans effet).
    pub fn enter(&mut self, current: BubblePlace) -> bool {
        if self.is_active() {
            return false;
        }
        self.before = Some(current);
        true
    }

    /// Sort du plein écran et rend la place d'avant ; `None` si la bulle n'y était pas.
    pub fn leave(&mut self) -> Option<BubblePlace> {
        self.before.take()
    }

    /// La taille que la bulle retrouve en revenant dans un coin : celle d'avant le plein écran, sinon celle
    /// qu'elle a (`current`).
    pub fn diameter_back(self, current: u32) -> u32 {
        self.before.map_or(current, |place| place.diameter)
    }

    /// La place à écrire dans les réglages : celle de la bulle, jamais celle du plein écran.
    pub fn place_to_keep(self, current: BubblePlace) -> Option<BubblePlace> {
        if self.is_active() {
            None
        } else {
            Some(current)
        }
    }

    /// La fenêtre du plein écran : tout l'écran (barre des tâches comprise), sans marge d'ombre. Rend la place
    /// (coin haut gauche, hauteur de l'écran) et la largeur, qui est celle de l'écran.
    pub fn place_on(screen: WorkArea) -> (BubblePlace, u32) {
        let place = BubblePlace {
            x: screen.left,
            y: screen.top,
            diameter: screen.height,
        };
        (place, screen.width)
    }
}
