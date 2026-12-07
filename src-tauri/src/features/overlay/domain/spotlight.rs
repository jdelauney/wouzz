// Projecteur : l'écran est assombri sauf un cercle autour du curseur. Pur calcul, sans Windows :
// rayon, opacité visée et rectangle du cercle (`docs/design.md` § 9, effets à l'écran).
// Le fondu (environ 0,2 s) est un calcul pur : la progression part de sa valeur courante vers 1
// (allumé) ou 0 (éteint), donc deux pressions très rapprochées ne font pas clignoter l'écran.

use std::time::Instant;

use crate::features::settings::domain::appearance::SpotlightAppearance;

/// Durée d'un fondu complet, de l'écran normal à l'écran assombri (ou l'inverse).
const FADE_DURATION_SECS: f32 = 0.2;

/// Rectangle englobant le cercle clair, en pixels, relatif au coin haut gauche de l'écran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoleBounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spotlight {
    /// Rayon du cercle clair à 100 % d'échelle.
    pub radius: f32,
    /// Opacité visée de l'écran assombri, de 0 (transparent) à 1 (noir).
    pub opacity: f32,
}

impl Default for Spotlight {
    /// Le projecteur du préréglage « Tutoriel » (160 px, 60 %).
    fn default() -> Self {
        Self::from_appearance(&SpotlightAppearance::tutorial())
    }
}

impl Spotlight {
    /// Le projecteur réglé dans les Réglages : rayon en pixels, assombrissement en pour cent.
    pub fn from_appearance(appearance: &SpotlightAppearance) -> Self {
        Self {
            radius: f32::from(appearance.radius),
            opacity: f32::from(appearance.darkness) / 100.0,
        }
    }
}

/// Fondu du projecteur : la progression (0 = écran normal, 1 = assombri) part de sa valeur
/// courante vers 1 si le projecteur est allumé, vers 0 sinon, au rythme de `FADE_DURATION_SECS`.
/// Il retient le dernier instant reçu pour mesurer le temps écoulé entre deux images.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpotlightFade {
    progress: f32,
    last_tick: Option<Instant>,
}

impl SpotlightFade {
    /// Avance le fondu jusqu'à l'instant `now` (la première image n'avance de rien).
    pub fn advance(&mut self, is_on: bool, now: Instant) {
        let elapsed = self
            .last_tick
            .replace(now)
            .map_or(0.0, |previous| now.duration_since(previous).as_secs_f32());
        self.advance_by(is_on, elapsed);
    }

    /// Avance le fondu de `elapsed_secs` secondes.
    pub fn advance_by(&mut self, is_on: bool, elapsed_secs: f32) {
        let step = elapsed_secs / FADE_DURATION_SECS;
        self.progress = if is_on {
            (self.progress + step).min(1.0)
        } else {
            (self.progress - step).max(0.0)
        };
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// L'écran est revenu à la normale : plus rien à assombrir.
    pub fn is_clear(&self) -> bool {
        self.progress <= 0.0
    }
}

impl Spotlight {
    /// Opacité sur 255 pour une progression de fondu donnée (0 = écran normal, 1 = assombri), telle
    /// que Windows l'attend pour une fenêtre à transparence uniforme.
    pub fn alpha_at(&self, progress: f32) -> u8 {
        (self.opacity.clamp(0.0, 1.0) * progress.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    /// Cercle clair centré sur `(center_x, center_y)`, à l'échelle `scale` (ppp / 96) de l'écran.
    pub fn hole_around(&self, center_x: i32, center_y: i32, scale: f32) -> HoleBounds {
        let radius = (self.radius * scale).round() as i32;
        HoleBounds {
            left: center_x - radius,
            top: center_y - radius,
            right: center_x + radius,
            bottom: center_y + radius,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fade_after(is_on: bool, progress: f32, elapsed_secs: f32) -> SpotlightFade {
        let mut fade = SpotlightFade {
            progress,
            last_tick: None,
        };
        fade.advance_by(is_on, elapsed_secs);
        fade
    }

    #[test]
    fn fade_in_takes_about_a_fifth_of_a_second() {
        let halfway = fade_after(true, 0.0, 0.1);
        assert!((halfway.progress() - 0.5).abs() < 1e-6);
        assert_eq!(fade_after(true, halfway.progress(), 0.5).progress(), 1.0);
    }

    #[test]
    fn fade_turns_around_from_the_current_value() {
        let rising = fade_after(true, 0.0, 0.1);
        let falling = fade_after(false, rising.progress(), 0.05);
        assert!((falling.progress() - 0.25).abs() < 1e-6);
        let cleared = fade_after(false, falling.progress(), 1.0);
        assert_eq!(cleared.progress(), 0.0);
        assert!(cleared.is_clear());
    }

    #[test]
    fn fade_measures_time_between_two_instants() {
        let start = Instant::now();
        let mut fade = SpotlightFade::default();
        fade.advance(true, start);
        assert_eq!(fade.progress(), 0.0);
        fade.advance(true, start + std::time::Duration::from_millis(100));
        assert!((fade.progress() - 0.5).abs() < 1e-3);
    }

    #[test]
    fn the_tutorial_spotlight_is_the_one_from_before_the_settings() {
        let spotlight = Spotlight::default();
        assert_eq!((spotlight.radius, spotlight.opacity), (160.0, 0.6));
    }

    #[test]
    fn the_spotlight_follows_its_settings() {
        let spotlight = Spotlight::from_appearance(&SpotlightAppearance {
            radius: 300,
            darkness: 80,
        });
        assert_eq!((spotlight.radius, spotlight.opacity), (300.0, 0.8));
        assert_eq!(spotlight.alpha_at(1.0), 204);
    }

    #[test]
    fn alpha_follows_progress_up_to_the_target_opacity() {
        let spotlight = Spotlight::default();
        assert_eq!(spotlight.alpha_at(0.0), 0);
        assert_eq!(spotlight.alpha_at(1.0), 153);
        assert_eq!(spotlight.alpha_at(2.0), 153);
    }
}
