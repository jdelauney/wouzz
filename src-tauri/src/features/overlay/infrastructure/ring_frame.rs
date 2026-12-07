// L'anneau dans le calque : sa place sur le curseur, son échelle selon l'écran, et son affichage ou son
// masquage. Ce sont des méthodes de `OverlayLoop` (`overlay_window`), rangées ici pour garder
// `overlay_window` sous 300 lignes ; la remise au premier plan de toutes les couches y reste.

use super::overlay_window::OverlayLoop;
use super::ring_bitmap::ScaledRing;
use super::screen::{cursor_position, is_cursor_visible, monitor_dpi};
use crate::features::overlay::domain::ring::Ring;
use crate::features::settings::AppearanceState;

impl OverlayLoop {
    /// Place l'anneau sur le curseur, et l'affiche s'il ne l'était pas encore.
    /// Masqué tant que Windows masque le curseur ; repasse au premier plan à intervalle régulier.
    pub(super) fn run_frame(&mut self) {
        // Échec possible sur un bureau verrouillé : l'image est sautée, la suivante réessaie.
        let Some(cursor) = cursor_position() else {
            return;
        };
        if !is_cursor_visible() {
            self.hide();
            // Le projecteur, lui, reste affiché : il doit continuer à être remis sous les autres.
            self.raise_if_due();
            return;
        }
        self.rescale_for(monitor_dpi(cursor));
        let bounds = self.rendering.ring.bounds_around(cursor.x, cursor.y);
        if self
            .window
            .present(self.rendering.bitmap.device_context(), bounds)
            .is_err()
        {
            return;
        }
        if !self.is_shown {
            self.window.show();
            self.is_shown = true;
        }
        self.raise_if_due();
    }

    /// L'image de l'anneau est refaite seulement quand les Réglages ont changé (numéro de version lu
    /// sans verrou), au plus une fois par image : un curseur glissé vite ne coûte qu'un dessin par image.
    pub(super) fn refresh_ring(&mut self, appearance: &AppearanceState) {
        let version = appearance.version();
        if version == self.ring_version {
            return;
        }
        let base = Ring::from_appearance(&appearance.current().ring);
        // Échec de dessin : on garde l'ancienne image et l'ancien numéro, la suivante réessaie.
        if let Ok(new_rendering) = ScaledRing::render(&base, self.rendering.dpi) {
            self.base_ring = base;
            self.rendering = new_rendering;
            self.ring_version = version;
        }
    }

    /// Le trait se redessine quand l'échelle de l'écran sous le curseur change.
    fn rescale_for(&mut self, dpi: u32) {
        if dpi == self.rendering.dpi {
            return;
        }
        // Échec de dessin : on garde l'ancienne image, la suivante réessaie.
        if let Ok(new_rendering) = ScaledRing::render(&self.base_ring, dpi) {
            self.rendering = new_rendering;
        }
    }

    pub(super) fn hide(&mut self) {
        if self.is_shown {
            self.window.hide();
            self.is_shown = false;
        }
    }
}
