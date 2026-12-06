// Calque d'effets : ce que Wouzz dessine par-dessus l'écran pour guider l'œil du spectateur.
// Le domaine (géométrie et couleurs de l'anneau) ne dépend pas de Windows ; la fenêtre Win32
// et le dessin Direct2D sont dans `infrastructure`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub mod domain {
    pub mod ring;
}

pub mod infrastructure {
    pub mod overlay_window;
}

/// État partagé des effets : le calque le lit à chaque image pour s'afficher ou se masquer.
/// Les effets sont actifs dès le lancement de Wouzz.
#[derive(Clone, Debug)]
pub struct EffectsState {
    effects_active: Arc<AtomicBool>,
}

impl EffectsState {
    pub fn new() -> Self {
        Self {
            effects_active: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn is_active(&self) -> bool {
        self.effects_active.load(Ordering::Relaxed)
    }

    pub fn set_active(&self, active: bool) {
        self.effects_active.store(active, Ordering::Relaxed);
    }
}

impl Default for EffectsState {
    fn default() -> Self {
        Self::new()
    }
}
