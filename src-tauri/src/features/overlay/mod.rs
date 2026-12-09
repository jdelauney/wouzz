// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::features::input::domain::shortcut::{HeldShortcut, Shortcut};
use domain::annotation_shape::AnnotationShape;
use domain::shape_keys::{ShapeKeysKept, digit_slot, required_hold};

pub mod domain {
    pub mod annotation;
    pub mod annotation_shape;
    pub mod click_wave;
    pub mod effects_state;
    pub mod keys_banner;
    pub mod keys_banner_layout;
    pub mod ring;
    pub mod shape_keys;
    pub mod shape_link;
    pub mod spotlight;
    pub mod typed_line;
}

pub mod infrastructure {
    pub mod annotation_canvas;
    pub mod annotation_cursor;
    pub mod annotation_geometry;
    pub mod annotation_layer;
    pub mod annotation_sign;
    pub mod annotation_window;
    pub mod banner_canvas;
    pub mod dark_window;
    pub mod effects_look;
    pub mod frame_pacing;
    pub mod keys_banner_layer;
    pub mod layered_window;
    pub mod overlay_window;
    pub mod physical_input;
    pub mod pixel_surface;
    pub mod ring_bitmap;
    pub mod ring_frame;
    pub mod screen;
    pub mod screen_annotations;
    pub mod spotlight_layer;
    pub mod wave_canvas;
    pub mod wave_layer;
}

// Les interrupteurs des effets vivent dans `domain::effects_state` ; ces chemins restent valides.
pub use domain::effects_state::{Effect, EffectsState};

/// État des annotations, partagé entre le fil des raccourcis (qui demande le dessin),
/// le calque (qui le démarre et dit si des traits existent) et, plus tard, le hook clavier (qui
/// lit « des traits existent » sans verrou). Les traits eux-mêmes restent dans le calque, en mémoire.
#[derive(Clone, Debug, Default)]
pub struct AnnotationsState {
    has_strokes: Arc<AtomicBool>,
    drawing_requested: Arc<AtomicBool>,
    clear_requested: Arc<AtomicBool>,
    is_holding: Arc<AtomicBool>,
    escape_held: Arc<AtomicBool>,
    /// La forme active (rang de `AnnotationShape`) : choisie par les touches 1 à 6 pendant le maintien.
    shape: Arc<AtomicU8>,
    /// Les chiffres dont l'appui est retenu pendant le maintien (un bit par touche).
    shape_keys_kept: ShapeKeysKept,
    /// Le raccourci du dessin (US-018) : le calque relit ses touches pendant le maintien.
    hold_shortcut: HeldShortcut,
}

impl AnnotationsState {
    /// Le raccourci du dessin tel qu'il est exigé maintenant (sans Maj pendant la grâce du pavé).
    pub fn hold_shortcut(&self) -> Shortcut {
        required_hold(
            self.hold_shortcut.get(),
            self.shape_keys_kept.is_shift_grace_active(),
        )
    }

    /// Un appui du pavé (hook clavier) : le Maj qui semble relâché juste après ne compte pas pendant la grâce.
    pub fn grant_keypad_shift_grace(&self, is_keypad_press: bool) {
        self.shape_keys_kept.grant_shift_grace_if(is_keypad_press);
    }

    /// Le créateur a changé le raccourci du dessin : le maintien suit les nouvelles touches.
    pub fn set_hold_shortcut(&self, shortcut: Shortcut) {
        self.hold_shortcut.set(shortcut);
    }

    /// La forme que dessinera le prochain trait.
    pub fn shape(&self) -> AnnotationShape {
        AnnotationShape::from_index(self.shape.load(Ordering::Relaxed))
    }

    pub fn set_shape(&self, shape: AnnotationShape) {
        self.shape.store(shape.index(), Ordering::Relaxed);
    }

    /// Règle des chiffres, lue par le hook clavier (sans verrou) : pendant le maintien du raccourci
    /// seulement, les dix chiffres (rangée du haut et pavé) sont retenus, répétitions comprises, et seuls
    /// 1 à 6 changent la forme. Le relâchement n'est retenu que si son appui l'a été. Hors maintien,
    /// l'application les reçoit comme d'habitude.
    pub fn keep_shape_key(&self, virtual_key: u32, is_press: bool) -> bool {
        if digit_slot(virtual_key).is_none() {
            return false;
        }
        // Le chiffre du raccourci d'annotation (ex. Ctrl + Alt + 4) reste à l'application : son appui a été
        // transmis avant le maintien, le retenir laisserait l'application avec une touche jamais relâchée.
        if virtual_key == self.hold_shortcut().key {
            return false;
        }
        if !is_press {
            return self.shape_keys_kept.take_release(virtual_key);
        }
        // Une répétition d'un appui retenu reste retenue, même après la fin du maintien.
        if !self.is_holding() && !self.shape_keys_kept.is_kept(virtual_key) {
            return false;
        }
        if let Some(shape) = AnnotationShape::from_key(virtual_key).filter(|_| self.is_holding()) {
            self.set_shape(shape);
        }
        self.shape_keys_kept.keep_press(virtual_key);
        true
    }

    /// L'appui de ce chiffre a été retenu et n'est pas encore relâché (le hook suit ses répétitions).
    pub fn is_shape_key_kept(&self, virtual_key: u32) -> bool {
        self.shape_keys_kept.is_kept(virtual_key)
    }

    /// Au moins un trait est à l'écran.
    pub fn has_strokes(&self) -> bool {
        self.has_strokes.load(Ordering::Relaxed)
    }

    pub fn set_has_strokes(&self, has_strokes: bool) {
        self.has_strokes.store(has_strokes, Ordering::Relaxed);
    }

    /// Règle du raccourci : effets coupés, il n'a aucun effet. Renvoie `true` si la demande est prise.
    pub fn request_drawing_if(&self, effects_active: bool) -> bool {
        if effects_active {
            self.drawing_requested.store(true, Ordering::Relaxed);
        }
        effects_active
    }

    /// Le maintien du raccourci du dessin est en cours (posé par le calque) : le hook souris n'y voit
    /// aucun clic à animer, les appuis servent à tracer.
    pub fn is_holding(&self) -> bool {
        self.is_holding.load(Ordering::Relaxed)
    }

    pub fn set_holding(&self, is_holding: bool) {
        self.is_holding.store(is_holding, Ordering::Relaxed);
    }

    /// Règle d'Échap, lue par le hook clavier (sans verrou) : s'il y a des traits, la demande
    /// d'effacement est posée et `true` dit que la touche est retenue ; sinon l'application la reçoit.
    /// Une touche retenue est mémorisée : son relâchement sera retenu aussi, et ses répétitions
    /// automatiques (appui maintenu, traits déjà effacés) le sont aussi, sans nouvelle demande.
    pub fn request_clear_if_strokes(&self) -> bool {
        if self.escape_held.load(Ordering::Relaxed) {
            return true;
        }
        let has_strokes = self.has_strokes();
        if has_strokes {
            self.clear_requested.store(true, Ordering::Relaxed);
            self.escape_held.store(true, Ordering::Relaxed);
        }
        has_strokes
    }

    /// Relâchement d'Échap, lu par le hook clavier : `true` s'il suit un appui retenu (l'application
    /// n'a jamais reçu l'appui, elle ne doit pas recevoir le relâchement).
    pub fn take_escape_release(&self) -> bool {
        self.escape_held.swap(false, Ordering::Relaxed)
    }

    /// Le calque prend la demande d'effacement (et la retire).
    pub fn take_clear_request(&self) -> bool {
        self.clear_requested.swap(false, Ordering::Relaxed)
    }

    /// Le calque prend la demande (et l'efface) : le raccourci a été pressé depuis la dernière image.
    pub fn take_drawing_request(&self) -> bool {
        self.drawing_requested.swap(false, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotation_shortcut_is_taken_once_when_effects_are_active() {
        let state = AnnotationsState::default();
        assert!(state.request_drawing_if(true));
        assert!(state.take_drawing_request());
        assert!(!state.take_drawing_request());
    }

    #[test]
    fn annotation_shortcut_does_nothing_when_effects_are_off() {
        let state = AnnotationsState::default();
        assert!(!state.request_drawing_if(false));
        assert!(!state.take_drawing_request());
    }

    #[test]
    fn escape_is_kept_and_clears_only_when_strokes_exist() {
        let state = AnnotationsState::default();
        assert!(!state.request_clear_if_strokes());
        assert!(!state.take_clear_request());
        state.set_has_strokes(true);
        assert!(state.request_clear_if_strokes());
        assert!(state.take_clear_request());
        assert!(!state.take_clear_request());
    }

    #[test]
    fn the_escape_release_is_kept_only_after_a_kept_press() {
        let state = AnnotationsState::default();
        assert!(!state.request_clear_if_strokes());
        assert!(!state.take_escape_release());
        state.set_has_strokes(true);
        assert!(state.request_clear_if_strokes());
        assert!(state.take_escape_release());
        assert!(!state.take_escape_release());
    }

    #[test]
    fn held_escape_keeps_its_repeats_and_its_release_then_a_new_press_passes() {
        let state = AnnotationsState::default();
        state.set_has_strokes(true);
        assert!(state.request_clear_if_strokes());
        assert!(state.take_clear_request());
        // Le calque a effacé les traits : les répétitions de l'appui restent retenues, sans nouvelle demande.
        state.set_has_strokes(false);
        assert!(state.request_clear_if_strokes());
        assert!(state.request_clear_if_strokes());
        assert!(!state.take_clear_request());
        // Le relâchement de cet appui est retenu aussi, une seule fois.
        assert!(state.take_escape_release());
        assert!(!state.take_escape_release());
        // Un nouvel Échap sans trait passe à l'application.
        assert!(!state.request_clear_if_strokes());
        assert!(!state.take_escape_release());
    }

    #[test]
    fn digit_keys_choose_the_shape_only_while_holding() {
        let state = AnnotationsState::default();
        assert!(!state.keep_shape_key(0x33, true));
        assert_eq!(state.shape(), AnnotationShape::Free);
        state.set_holding(true);
        assert!(state.keep_shape_key(0x33, true));
        assert_eq!(state.shape(), AnnotationShape::Arrow);
        // Le 6 n'a pas été retenu : son relâchement passe à l'application.
        assert!(!state.keep_shape_key(0x36, false));
        assert_eq!(state.shape(), AnnotationShape::Arrow);
        // Chiffres réservés au dessin : le 7 et le 9 sont retenus pendant le maintien, sans changer la forme.
        assert!(state.keep_shape_key(0x37, true));
        assert!(state.keep_shape_key(0x39, true));
        assert_eq!(state.shape(), AnnotationShape::Arrow);
        assert!(!state.keep_shape_key(0x41, true));
    }

    #[test]
    fn annotation_shortcut_on_a_digit_keeps_its_key_out_of_the_shape_choice() {
        let state = AnnotationsState::default();
        // Ctrl + Alt + 4 : le 4 du raccourci ne choisit pas la forme, même pendant le maintien.
        state.set_hold_shortcut(Shortcut {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: 0x34,
        });
        state.set_holding(true);
        state.set_shape(AnnotationShape::Ellipse);
        assert!(!state.keep_shape_key(0x34, true));
        assert!(!state.keep_shape_key(0x34, false));
        assert_eq!(state.shape(), AnnotationShape::Ellipse);
        // Un autre chiffre reste une touche de forme.
        assert!(state.keep_shape_key(0x31, true));
        assert_eq!(state.shape(), AnnotationShape::Free);
    }

    #[test]
    fn the_holding_flag_follows_the_layer() {
        let state = AnnotationsState::default();
        assert!(!state.is_holding());
        state.set_holding(true);
        assert!(state.is_holding());
        state.set_holding(false);
        assert!(!state.is_holding());
    }
}
