// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, Ordering};

use crate::features::input::domain::shortcut::{HeldShortcut, Shortcut};
use domain::annotation_shape::AnnotationShape;
use domain::shape_wheel::wheel_steps;

pub mod domain {
    pub mod annotation;
    pub mod annotation_shape;
    pub mod click_wave;
    pub mod effects_state;
    pub mod keys_banner;
    pub mod keys_banner_layout;
    pub mod ring;
    pub mod shape_link;
    pub mod shape_wheel;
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
    /// La forme active (rang de `AnnotationShape`) : choisie à la molette pendant le maintien.
    shape: Arc<AtomicU8>,
    /// Crans de molette fins pas encore comptés (moins d'un cran entier), posés et lus par le hook souris.
    wheel_rest: Arc<AtomicI32>,
    /// Le raccourci du dessin (US-018) : le calque relit ses touches pendant le maintien.
    hold_shortcut: HeldShortcut,
}

impl AnnotationsState {
    /// Le raccourci du dessin tel qu'il est réglé.
    pub fn hold_shortcut(&self) -> Shortcut {
        self.hold_shortcut.get()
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

    /// Règle de la molette, lue par le hook souris (sans verrou) : pendant le maintien du raccourci
    /// seulement, un cran vers l'avant (`delta` positif) passe à la forme suivante, vers l'arrière à la
    /// précédente, en boucle. `true` : la molette est retenue (la page dessous ne défile pas). Hors maintien,
    /// rien n'est retenu et le cumul des crans fins repart de zéro.
    pub fn take_wheel(&self, delta: i32) -> bool {
        if !self.is_holding() {
            self.wheel_rest.store(0, Ordering::Relaxed);
            return false;
        }
        let (steps, rest) = wheel_steps(self.wheel_rest.load(Ordering::Relaxed), delta);
        self.wheel_rest.store(rest, Ordering::Relaxed);
        if steps != 0 {
            self.set_shape(self.shape().stepped(steps));
        }
        true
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
    fn the_wheel_chooses_the_shape_only_while_holding() {
        let state = AnnotationsState::default();
        assert!(!state.take_wheel(120));
        assert_eq!(state.shape(), AnnotationShape::Free);
        state.set_holding(true);
        assert!(state.take_wheel(120));
        assert_eq!(state.shape(), AnnotationShape::Line);
        assert!(state.take_wheel(-120));
        assert_eq!(state.shape(), AnnotationShape::Free);
        // Vers l'arrière depuis la première forme : retour à la dernière.
        assert!(state.take_wheel(-120));
        assert_eq!(state.shape(), AnnotationShape::Ellipse);
    }

    #[test]
    fn fine_wheel_notches_add_up_to_one_step() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        assert!(state.take_wheel(40));
        assert!(state.take_wheel(40));
        assert_eq!(state.shape(), AnnotationShape::Free);
        assert!(state.take_wheel(40));
        assert_eq!(state.shape(), AnnotationShape::Line);
    }

    #[test]
    fn the_rest_of_fine_notches_is_dropped_outside_the_hold() {
        let state = AnnotationsState::default();
        state.set_holding(true);
        assert!(state.take_wheel(100));
        state.set_holding(false);
        assert!(!state.take_wheel(100));
        state.set_holding(true);
        assert!(state.take_wheel(100));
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
