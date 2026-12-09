// Effacement automatique des annotations (US-030) : chaque trait terminé reçoit une échéance
// (fin du tracé + délai réglé) ; passée l'échéance, il s'efface par un fondu bref, puis il est retiré.
// Règle pure : l'instant est toujours passé en paramètre, jamais lu ici (testable sans horloge réelle).
// « Jamais » (pas de délai) : le trait n'a pas d'échéance et reste jusqu'à Échap.

use std::time::{Duration, Instant};

use super::{Annotations, ScreenArea, Stroke};

/// Durée du fondu d'un trait qui s'efface.
pub const FADE_DURATION: Duration = Duration::from_millis(300);

impl Stroke {
    /// Opacité du trait à l'instant `now` : 1 jusqu'à l'échéance, puis décroît jusqu'à 0 en
    /// `FADE_DURATION`. Un trait sans échéance (en cours, ou « Jamais ») reste à 1.
    pub fn opacity_at(&self, now: Instant) -> f32 {
        let Some(start) = self.expires_at else {
            return 1.0;
        };
        let elapsed = now.saturating_duration_since(start);
        (1.0 - elapsed.as_secs_f32() / FADE_DURATION.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// Le fondu est en cours : l'échéance est passée et le trait n'a pas encore disparu.
    fn is_fading_at(&self, now: Instant) -> bool {
        self.expires_at.is_some_and(|start| now >= start) && self.opacity_at(now) > 0.0
    }
}

impl Annotations {
    /// Ferme le trait en cours (voir `end_stroke`) et, s'il est gardé, lui donne son échéance :
    /// `now` + `clear_after`. Sans délai (`None`, « Jamais »), le trait reste jusqu'à Échap.
    pub fn end_stroke_at(&mut self, now: Instant, clear_after: Option<Duration>) -> bool {
        let was_open = self.is_stroke_open;
        let is_dot = self.end_stroke();
        if let (true, false, Some(delay)) = (was_open, is_dot, clear_after)
            && let Some(stroke) = self.strokes.last_mut()
        {
            stroke.expires_at = Some(now + delay);
        }
        is_dot
    }

    /// Les traits à dessiner sur `screen` à l'instant `now`, avec leur opacité (les traits dont le
    /// fondu est fini sont écartés).
    pub fn visible_on(
        &self,
        screen: ScreenArea,
        now: Instant,
    ) -> impl Iterator<Item = (&Stroke, f32)> {
        self.drawable_on(screen).filter_map(move |stroke| {
            let opacity = stroke.opacity_at(now);
            (opacity > 0.0).then_some((stroke, opacity))
        })
    }

    /// Retire les traits dont le fondu est fini. Renvoie `true` si au moins un trait est retiré.
    pub fn drop_faded(&mut self, now: Instant) -> bool {
        let before = self.strokes.len();
        self.strokes.retain(|stroke| stroke.opacity_at(now) > 0.0);
        self.strokes.len() != before
    }

    /// Au moins un trait est en plein fondu : l'écran est à redessiner à chaque image.
    pub fn is_fading(&self, now: Instant) -> bool {
        self.strokes.iter().any(|stroke| stroke.is_fading_at(now))
    }
}
