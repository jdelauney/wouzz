// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::features::settings::domain::presets::Preset;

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

/// Les effets que le panneau coupe un à un (en plus de l'interrupteur général).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Ring,
    ClickEffects,
    KeyDisplay,
    /// Le projecteur : Ctrl + Maj + S change le même interrupteur que le panneau.
    Spotlight,
    /// La bulle caméra : l'interrupteur est le souhait du créateur, la webcam suit.
    Camera,
}

/// Nombre d'effets, donc d'interrupteurs.
const EFFECT_COUNT: usize = 5;

impl Effect {
    /// Place de l'effet dans la liste des interrupteurs.
    fn index(self) -> usize {
        match self {
            Self::Ring => 0,
            Self::ClickEffects => 1,
            Self::KeyDisplay => 2,
            Self::Spotlight => 3,
            Self::Camera => 4,
        }
    }
}

/// État partagé des effets : le calque le lit à chaque image pour s'afficher ou se masquer.
/// L'interrupteur général et ceux de chaque effet sont indépendants : le général ne réécrit jamais
/// les autres, et un effet est « montré » quand le général ET son interrupteur sont actifs.
/// Tout est atomique, lu sans verrou (le calque lit à 60 i/s). Les interrupteurs par effet ne sont
/// gardés qu'en mémoire : au lancement, le préréglage actif décide.
#[derive(Clone, Debug)]
pub struct EffectsState {
    effects_active: Arc<AtomicBool>,
    switches: Arc<[AtomicBool; EFFECT_COUNT]>,
}

impl EffectsState {
    pub fn new() -> Self {
        Self::with_active(true)
    }

    /// Général au choix, tous les effets actifs.
    pub fn with_active(is_active: bool) -> Self {
        Self::with_switches(is_active, |_| true)
    }

    /// État de départ voulu par le préréglage actif : le général, puis l'anneau, les effets de clic et
    /// l'affichage des touches selon le préréglage. Le projecteur et la bulle caméra démarrent coupés,
    /// quel que soit le préréglage (aucun ne les porte).
    pub fn at_launch(is_active: bool, preset: &Preset) -> Self {
        Self::with_switches(is_active, |effect| match effect {
            Effect::Ring => preset.has_ring,
            Effect::ClickEffects => preset.has_click_effects,
            Effect::KeyDisplay => preset.has_key_display,
            Effect::Spotlight | Effect::Camera => false,
        })
    }

    fn with_switches(is_active: bool, wanted: impl Fn(Effect) -> bool) -> Self {
        let switches = [
            Effect::Ring,
            Effect::ClickEffects,
            Effect::KeyDisplay,
            Effect::Spotlight,
            Effect::Camera,
        ]
        .map(|effect| AtomicBool::new(wanted(effect)));
        Self {
            effects_active: Arc::new(AtomicBool::new(is_active)),
            switches: Arc::new(switches),
        }
    }

    /// L'interrupteur propre à l'effet, quel que soit le général (le panneau le montre grisé).
    pub fn is_switch_on(&self, effect: Effect) -> bool {
        self.switches[effect.index()].load(Ordering::Relaxed)
    }

    /// Inverse l'interrupteur de l'effet d'un seul geste et renvoie son nouvel état.
    pub fn toggle_switch(&self, effect: Effect) -> bool {
        !self.switches[effect.index()].fetch_xor(true, Ordering::Relaxed)
    }

    /// Pose l'interrupteur de l'effet (la bulle qui n'a pas pu s'ouvrir le remet sur coupé).
    pub fn set_switch(&self, effect: Effect, is_on: bool) {
        self.switches[effect.index()].store(is_on, Ordering::Relaxed);
    }

    /// Ce que voit le créateur : général actif ET interrupteur de l'effet actif.
    pub fn shows(&self, effect: Effect) -> bool {
        self.is_active() && self.is_switch_on(effect)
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

    const ALL_EFFECTS: [Effect; 5] = [
        Effect::Ring,
        Effect::ClickEffects,
        Effect::KeyDisplay,
        Effect::Spotlight,
        Effect::Camera,
    ];

    #[test]
    fn an_effect_is_shown_only_when_the_general_and_its_switch_are_on() {
        let state = EffectsState::new();
        assert!(state.shows(Effect::ClickEffects));
        state.toggle_switch(Effect::ClickEffects);
        assert!(!state.shows(Effect::ClickEffects));
        // Les autres effets restent montrés.
        assert!(state.shows(Effect::Ring));
        assert!(state.shows(Effect::KeyDisplay));
        state.toggle_switch(Effect::ClickEffects);
        state.set_active(false);
        assert!(!state.shows(Effect::ClickEffects));
    }

    #[test]
    fn all_switches_off_with_the_general_on_shows_nothing_and_keeps_the_general() {
        let state = EffectsState::new();
        for effect in ALL_EFFECTS {
            state.toggle_switch(effect);
        }
        assert!(state.is_active());
        assert!(ALL_EFFECTS.iter().all(|effect| !state.shows(*effect)));
    }

    #[test]
    fn the_general_never_rewrites_the_switches() {
        let state = EffectsState::new();
        state.toggle_switch(Effect::ClickEffects);
        state.toggle();
        state.toggle();
        state.set_active(true);
        assert!(!state.is_switch_on(Effect::ClickEffects));
        assert!(state.is_switch_on(Effect::Ring));
        assert!(state.is_switch_on(Effect::KeyDisplay));
        // Coupé, le général laisse voir les interrupteurs tels quels (le panneau les grise).
        state.set_active(false);
        assert!(!state.is_switch_on(Effect::ClickEffects));
        assert!(state.is_switch_on(Effect::Ring));
    }

    #[test]
    fn launch_follows_the_active_preset() {
        let state = EffectsState::at_launch(true, &Preset::tutorial());
        assert!(state.shows(Effect::Ring));
        assert!(state.shows(Effect::ClickEffects));
        assert!(state.shows(Effect::KeyDisplay));
        // Le projecteur et la bulle caméra démarrent coupés, quel que soit le préréglage.
        assert!(!state.is_switch_on(Effect::Spotlight));
        assert!(!state.is_switch_on(Effect::Camera));

        let mut without_clicks = Preset::tutorial();
        without_clicks.has_click_effects = false;
        let state = EffectsState::at_launch(true, &without_clicks);
        assert!(state.shows(Effect::Ring));
        assert!(!state.shows(Effect::ClickEffects));
        assert!(state.shows(Effect::KeyDisplay));
    }

    /// Ctrl + Maj + S et l'interrupteur « Projecteur » du panneau sont le même interrupteur.
    #[test]
    fn the_spotlight_shortcut_changes_the_spotlight_switch() {
        let state = EffectsState::at_launch(true, &Preset::tutorial());
        assert!(state.toggle_switch(Effect::Spotlight));
        assert!(state.shows(Effect::Spotlight));
        assert!(!state.toggle_switch(Effect::Spotlight));
        assert!(!state.shows(Effect::Spotlight));
    }

    #[test]
    fn the_spotlight_stays_hidden_while_the_general_is_off() {
        let state = EffectsState::at_launch(false, &Preset::tutorial());
        // Le raccourci change l'interrupteur, mais rien ne s'affiche tant que le général est coupé.
        assert!(state.toggle_switch(Effect::Spotlight));
        assert!(state.is_switch_on(Effect::Spotlight));
        assert!(!state.shows(Effect::Spotlight));
        state.set_active(true);
        assert!(state.shows(Effect::Spotlight));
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
