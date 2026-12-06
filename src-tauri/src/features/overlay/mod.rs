// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub mod domain {
    pub mod click_wave;
    pub mod keys_banner;
    pub mod ring;
    pub mod typed_line;
}

pub mod infrastructure {
    pub mod banner_canvas;
    pub mod keys_banner_layer;
    pub mod layered_window;
    pub mod overlay_window;
    pub mod pixel_surface;
    pub mod ring_bitmap;
    pub mod screen;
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
