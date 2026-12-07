// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub mod domain {
    pub mod annotation;
    pub mod click_wave;
    pub mod keys_banner;
    pub mod ring;
    pub mod spotlight;
    pub mod typed_line;
}

pub mod infrastructure {
    pub mod annotation_canvas;
    pub mod annotation_cursor;
    pub mod annotation_layer;
    pub mod annotation_window;
    pub mod banner_canvas;
    pub mod dark_window;
    pub mod frame_pacing;
    pub mod keys_banner_layer;
    pub mod layered_window;
    pub mod overlay_window;
    pub mod physical_input;
    pub mod pixel_surface;
    pub mod ring_bitmap;
    pub mod screen;
    pub mod screen_annotations;
    pub mod spotlight_layer;
    pub mod wave_canvas;
    pub mod wave_layer;
}

/// État partagé des effets : le calque le lit à chaque image pour s'afficher ou se masquer.
/// Les effets sont actifs dès le lancement de Wouzz.
#[derive(Clone, Debug)]
pub struct EffectsState {
    effects_active: Arc<AtomicBool>,
}

impl EffectsState {
    pub fn new() -> Self {
        Self::with_active(true)
    }

    /// État de départ voulu par le préréglage actif.
    pub fn with_active(is_active: bool) -> Self {
        Self {
            effects_active: Arc::new(AtomicBool::new(is_active)),
        }
    }

    pub fn is_active(&self) -> bool {
        self.effects_active.load(Ordering::Relaxed)
    }

    /// Allume ou éteint les effets (« Terminer » à l'accueil les allume).
    pub fn set_active(&self, is_active: bool) {
        self.effects_active.store(is_active, Ordering::Relaxed);
    }

    /// Inverse l'état d'un seul geste (sans lecture puis écriture séparées) et renvoie le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.effects_active.fetch_xor(true, Ordering::Relaxed)
    }
}

impl Default for EffectsState {
    fn default() -> Self {
        Self::new()
    }
}

/// État du projecteur : allumé ou éteint, partagé entre le fil du raccourci (qui l'inverse) et le
/// calque (qui le lit à chaque image). En mémoire seulement : éteint à chaque lancement.
#[derive(Clone, Debug, Default)]
pub struct SpotlightState {
    is_on: Arc<AtomicBool>,
}

impl SpotlightState {
    pub fn is_on(&self) -> bool {
        self.is_on.load(Ordering::Relaxed)
    }

    pub fn turn_off(&self) {
        self.is_on.store(false, Ordering::Relaxed);
    }

    /// Inverse l'état d'un seul geste et renvoie le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.is_on.fetch_xor(true, Ordering::Relaxed)
    }

    /// Règle du raccourci : effets coupés, il n'allume rien. Renvoie le nouvel état du projecteur.
    pub fn toggle_if(&self, effects_active: bool) -> bool {
        if effects_active {
            self.toggle()
        } else {
            self.is_on()
        }
    }
}

/// État des annotations, partagé entre le fil du raccourci Ctrl + Maj + D (qui demande le dessin),
/// le calque (qui le démarre et dit si des traits existent) et, plus tard, le hook clavier (qui
/// lit « des traits existent » sans verrou). Les traits eux-mêmes restent dans le calque, en mémoire.
#[derive(Clone, Debug, Default)]
pub struct AnnotationsState {
    has_strokes: Arc<AtomicBool>,
    drawing_requested: Arc<AtomicBool>,
    clear_requested: Arc<AtomicBool>,
    is_holding: Arc<AtomicBool>,
    escape_held: Arc<AtomicBool>,
}

impl AnnotationsState {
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

    /// Le maintien de Ctrl + Maj + D est en cours (posé par le calque) : le hook souris n'y voit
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
    fn shortcut_toggles_the_spotlight_when_effects_are_active() {
        let state = SpotlightState::default();
        assert!(state.toggle_if(true));
        assert!(!state.toggle_if(true));
    }

    #[test]
    fn shortcut_lights_nothing_when_effects_are_off() {
        let state = SpotlightState::default();
        assert!(!state.toggle_if(false));
        assert!(!state.is_on());
    }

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
    fn the_holding_flag_follows_the_layer() {
        let state = AnnotationsState::default();
        assert!(!state.is_holding());
        state.set_holding(true);
        assert!(state.is_holding());
        state.set_holding(false);
        assert!(!state.is_holding());
    }
}
