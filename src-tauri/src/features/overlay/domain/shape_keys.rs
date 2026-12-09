// Chiffres retenus pendant le maintien du raccourci du dessin : les dix chiffres de la rangée du haut et
// du pavé numérique, un bit par touche (`digit_slot`). Le hook clavier lit et change ce masque sans
// verrou. Un relâchement n'est retenu que si son appui l'a été : l'application ne reçoit jamais un
// relâchement sans son appui.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// Rang d'une touche chiffre dans le masque : « 0 » à « 9 » de la rangée du haut (0x30-0x39), puis du
/// pavé numérique (0x60-0x69), soit 0 à 19. `None` pour toute autre touche.
pub fn digit_slot(virtual_key: u32) -> Option<u32> {
    match virtual_key {
        0x30..=0x39 => Some(virtual_key - 0x30),
        0x60..=0x69 => Some(virtual_key - 0x60 + 10),
        _ => None,
    }
}

/// Masque atomique des chiffres dont l'appui est retenu (un bit par touche).
#[derive(Clone, Debug, Default)]
pub struct ShapeKeysKept {
    kept: Arc<AtomicU32>,
}

impl ShapeKeysKept {
    /// Bit de la touche dans le masque ; 0 pour une touche qui n'est pas un chiffre, sans effet sur le masque.
    fn bit(virtual_key: u32) -> u32 {
        digit_slot(virtual_key).map_or(0, |slot| 1 << slot)
    }

    /// L'appui de cette touche a été retenu et n'est pas encore relâché.
    pub fn is_kept(&self, virtual_key: u32) -> bool {
        self.kept.load(Ordering::Relaxed) & Self::bit(virtual_key) != 0
    }

    /// Pose le bit : l'appui de cette touche est retenu (répétitions comprises).
    pub fn keep_press(&self, virtual_key: u32) {
        self.kept
            .fetch_or(Self::bit(virtual_key), Ordering::Relaxed);
    }

    /// Relâchement : `true` si son appui a été retenu. Le bit est effacé dans tous les cas.
    pub fn take_release(&self, virtual_key: u32) -> bool {
        let bit = Self::bit(virtual_key);
        self.kept.fetch_and(!bit, Ordering::Relaxed) & bit != 0
    }
}

#[cfg(test)]
mod tests {
    use crate::features::overlay::AnnotationsState;
    use crate::features::overlay::domain::annotation_shape::AnnotationShape;

    #[test]
    fn a_release_whose_press_was_not_kept_passes_even_while_holding() {
        let state = AnnotationsState::default();
        // Appui hors maintien : l'application le reçoit.
        assert!(!state.keep_shape_key(0x33, true));
        // Relâchement pendant le maintien : il passe aussi.
        state.set_holding(true);
        assert!(!state.keep_shape_key(0x33, false));
        assert!(!state.is_shape_key_kept(0x33));
    }

    #[test]
    fn a_release_whose_press_was_kept_is_kept_even_after_the_hold_ends() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        assert!(state.keep_shape_key(0x33, true));
        assert!(state.is_shape_key_kept(0x33));
        // Le calque s'arrête en plein maintien : la répétition de l'appui reste retenue, sans changer la forme.
        state.set_holding(false);
        assert!(state.keep_shape_key(0x33, true));
        assert_eq!(state.shape(), AnnotationShape::Arrow);
        // Le relâchement suit l'appui retenu, une seule fois.
        assert!(state.keep_shape_key(0x33, false));
        assert!(!state.is_shape_key_kept(0x33));
        assert!(!state.keep_shape_key(0x33, false));
    }

    #[test]
    fn each_shape_key_keeps_its_own_press_and_release() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        assert!(state.keep_shape_key(0x31, true));
        assert!(state.keep_shape_key(0x36, true));
        assert!(state.keep_shape_key(0x31, false));
        assert!(!state.keep_shape_key(0x31, false));
        assert!(state.keep_shape_key(0x36, false));
    }

    #[test]
    fn every_digit_is_kept_while_holding_but_only_one_to_six_change_the_shape() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        state.set_shape(AnnotationShape::Ellipse);
        for key in [0x30, 0x37, 0x39, 0x60, 0x69] {
            assert!(state.keep_shape_key(key, true), "appui {key:#x}");
            assert!(state.keep_shape_key(key, false), "relâchement {key:#x}");
        }
        assert_eq!(state.shape(), AnnotationShape::Ellipse);
        // Une lettre n'est jamais retenue, même pendant le maintien.
        assert!(!state.keep_shape_key(0x41, true));
    }

    #[test]
    fn digits_outside_the_hold_pass_to_the_application() {
        let state = AnnotationsState::default();
        for key in [0x30, 0x39, 0x60, 0x69] {
            assert!(!state.keep_shape_key(key, true), "appui {key:#x}");
        }
    }

    #[test]
    fn the_top_row_and_the_numpad_keep_their_own_presses() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        assert!(state.keep_shape_key(0x31, true));
        assert!(state.keep_shape_key(0x61, true));
        assert!(state.keep_shape_key(0x31, false));
        assert!(
            state.is_shape_key_kept(0x61),
            "le « 1 » du pavé garde son appui"
        );
        assert!(state.keep_shape_key(0x61, false));
        assert!(!state.is_shape_key_kept(0x61));
    }
}
