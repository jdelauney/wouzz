// Touches 1 à 6 retenues pendant le maintien du raccourci du dessin, un bit par forme (rang de
// `AnnotationShape`). Le hook clavier lit et change ce masque sans verrou. Un relâchement n'est retenu
// que si son appui l'a été : l'application ne reçoit jamais un relâchement sans son appui.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::annotation_shape::AnnotationShape;

/// Masque atomique des touches de forme dont l'appui est retenu (un bit par forme).
#[derive(Clone, Debug, Default)]
pub struct ShapeKeysKept {
    kept: Arc<AtomicU8>,
}

impl ShapeKeysKept {
    /// Bit de la forme dans le masque.
    fn bit(shape: AnnotationShape) -> u8 {
        1u8 << shape.index()
    }

    /// L'appui de cette touche a été retenu et n'est pas encore relâché.
    pub fn is_kept(&self, shape: AnnotationShape) -> bool {
        self.kept.load(Ordering::Relaxed) & Self::bit(shape) != 0
    }

    /// Pose le bit : l'appui de cette touche est retenu (répétitions comprises).
    pub fn keep_press(&self, shape: AnnotationShape) {
        self.kept.fetch_or(Self::bit(shape), Ordering::Relaxed);
    }

    /// Relâchement : `true` si son appui a été retenu. Le bit est effacé dans tous les cas.
    pub fn take_release(&self, shape: AnnotationShape) -> bool {
        let bit = Self::bit(shape);
        self.kept.fetch_and(!bit, Ordering::Relaxed) & bit != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::overlay::AnnotationsState;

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
}
