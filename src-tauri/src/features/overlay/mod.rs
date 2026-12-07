// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub mod domain {
    pub mod click_wave;
    pub mod keys_banner;
    pub mod ring;
    pub mod spotlight;
    pub mod typed_line;
}

pub mod infrastructure {
    pub mod banner_canvas;
    pub mod dark_window;
    pub mod keys_banner_layer;
    pub mod layered_window;
    pub mod overlay_window;
    pub mod pixel_surface;
    pub mod ring_bitmap;
    pub mod screen;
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
}
