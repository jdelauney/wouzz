// Projecteur : l'écran est assombri sauf un cercle autour du curseur. Pur calcul, sans Windows :
// rayon, opacité visée et rectangle du cercle (`docs/design.md` § 9, effets à l'écran).
// Le fondu (environ 0,2 s) est un calcul pur : la progression part de sa valeur courante vers 1
// (allumé) ou 0 (éteint), donc deux pressions très rapprochées ne font pas clignoter l'écran.

/// Rayon du cercle clair, en pixels à 100 % d'échelle.
const DEFAULT_RADIUS: f32 = 160.0;
/// Durée d'un fondu complet, de l'écran normal à l'écran assombri (ou l'inverse).
const FADE_DURATION_SECS: f32 = 0.2;
/// Part de noir posée sur l'écran assombri : le reste du bureau reste lisible.
const DEFAULT_OPACITY: f32 = 0.6;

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
    fn default() -> Self {
        Self {
            radius: DEFAULT_RADIUS,
            opacity: DEFAULT_OPACITY,
        }
    }
}

/// Progression du fondu après `elapsed_secs` secondes, vers 1 si le projecteur est allumé, vers 0
/// sinon. Part toujours de la progression courante.
pub fn advance_fade(progress: f32, is_on: bool, elapsed_secs: f32) -> f32 {
    let step = elapsed_secs / FADE_DURATION_SECS;
    if is_on {
        (progress + step).min(1.0)
    } else {
        (progress - step).max(0.0)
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

    #[test]
    fn fade_in_takes_about_a_fifth_of_a_second() {
        let halfway = advance_fade(0.0, true, 0.1);
        assert!((halfway - 0.5).abs() < 1e-6);
        assert_eq!(advance_fade(halfway, true, 0.5), 1.0);
    }

    #[test]
    fn fade_turns_around_from_the_current_value() {
        let rising = advance_fade(0.0, true, 0.1);
        let falling = advance_fade(rising, false, 0.05);
        assert!((falling - 0.25).abs() < 1e-6);
        assert_eq!(advance_fade(falling, false, 1.0), 0.0);
    }

    #[test]
    fn alpha_follows_progress_up_to_the_target_opacity() {
        let spotlight = Spotlight::default();
        assert_eq!(spotlight.alpha_at(0.0), 0);
        assert_eq!(spotlight.alpha_at(1.0), 153);
        assert_eq!(spotlight.alpha_at(2.0), 153);
    }
}
