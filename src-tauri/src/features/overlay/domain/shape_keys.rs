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

/// Code de la touche de chiffre telle qu'elle compte pour le dessin. Avec Maj enfoncée, Windows envoie pour
/// le pavé numérique une touche de navigation (Fin, Bas, Page suiv., Inser…) au lieu de « 1 », « 2 »… ; le
/// code de balayage non étendu dit quelle touche du pavé c'est (jeu 1 : 0x52 pour 0, puis 1 à 9). Une flèche
/// étendue (drapeau étendu) n'est jamais un chiffre : elle reste telle quelle. `flags` : ceux de KBDLLHOOKSTRUCT.
pub fn shape_key_code(virtual_key: u32, scan_code: u32, flags: u32) -> u32 {
    const NAVIGATION_KEYS: [u32; 10] = [0x23, 0x28, 0x22, 0x25, 0x0C, 0x27, 0x24, 0x26, 0x21, 0x2D];
    // Indice = chiffre du pavé : 0x52 pour 0, 0x4F pour 1, 0x50 pour 2… 0x49 pour 9.
    const KEYPAD_SCAN_CODES: [u32; 10] =
        [0x52, 0x4F, 0x50, 0x51, 0x4B, 0x4C, 0x4D, 0x47, 0x48, 0x49];
    // LLKHF_EXTENDED (0x01) : la touche vient du bloc étendu (flèches et Inser, Suppr… seuls).
    const LLKHF_EXTENDED: u32 = 0x01;
    if flags & LLKHF_EXTENDED != 0 || !NAVIGATION_KEYS.contains(&virtual_key) {
        return virtual_key;
    }
    KEYPAD_SCAN_CODES
        .iter()
        .position(|code| *code == scan_code)
        .map_or(virtual_key, |digit| 0x60 + digit as u32)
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
    use super::shape_key_code;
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

    #[test]
    fn a_numpad_key_sent_as_navigation_with_shift_chooses_its_shape() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        state.set_shape(AnnotationShape::Ellipse);
        // Maj + pavé « 3 » : Windows envoie Page suivante (0x22), avec le code de balayage du « 3 » (0x51).
        let key = shape_key_code(0x22, 0x51, 0);
        assert_eq!(key, 0x63);
        assert!(state.keep_shape_key(key, true));
        assert_eq!(state.shape(), AnnotationShape::Arrow);
        assert!(state.keep_shape_key(key, false));
    }

    #[test]
    fn an_extended_arrow_is_never_a_digit() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        // Flèche du bloc de navigation (drapeau étendu) : même code de balayage, pas un chiffre.
        assert_eq!(shape_key_code(0x28, 0x50, 1), 0x28);
        assert!(!state.keep_shape_key(shape_key_code(0x28, 0x50, 1), true));
    }

    #[test]
    fn navigation_keys_without_a_numpad_scan_code_stay_as_they_are() {
        assert_eq!(shape_key_code(0x23, 0x4F, 0), 0x61);
        assert_eq!(shape_key_code(0x2D, 0x52, 0), 0x60);
        assert_eq!(shape_key_code(0x23, 0x1E, 0), 0x23);
    }
}
