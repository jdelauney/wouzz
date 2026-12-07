// L'anneau dans le calque : sa place sur le curseur, son échelle selon l'écran, et son affichage ou son
// masquage. Ce sont des méthodes de `OverlayLoop` (`overlay_window`), rangées ici pour garder
// `overlay_window` sous 300 lignes ; la remise au premier plan de toutes les couches y reste.

use super::overlay_window::OverlayLoop;
use super::ring_bitmap::ScaledRing;
use super::screen::{cursor_position, is_cursor_visible, monitor_dpi};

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
