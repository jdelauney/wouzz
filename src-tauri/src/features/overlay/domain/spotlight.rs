// Projecteur : l'écran est assombri sauf un cercle autour du curseur. Pur calcul, sans Windows :
// rayon, opacité visée et rectangle du cercle (`docs/design.md` § 9, effets à l'écran).
// Le fondu (environ 0,2 s) s'ajoutera ici ; pour l'instant l'opacité visée est appliquée d'un coup.

/// Rayon du cercle clair, en pixels à 100 % d'échelle.
const DEFAULT_RADIUS: f32 = 160.0;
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

impl Spotlight {
    /// Opacité sur 255, telle que Windows l'attend pour une fenêtre à transparence uniforme.
    pub fn alpha(&self) -> u8 {
        (self.opacity.clamp(0.0, 1.0) * 255.0).round() as u8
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
