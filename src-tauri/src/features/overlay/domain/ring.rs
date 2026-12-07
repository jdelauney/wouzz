// Anneau autour du curseur : taille, épaisseur, couleurs (`docs/design.md` § 9) et rectangle
// à dessiner autour d'un point. Pur calcul, sans Windows : se teste sans écran.
// L'anneau réglé par la personne vient de `Ring::from_appearance` (rubrique « Anneau » des Réglages).

use crate::features::settings::domain::appearance::RingAppearance;

/// Couleur opaque, canaux de 0 à 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// `--violet-500` : le trait de l'anneau.
const RING_COLOR: Color = Color {
    red: 0xb8,
    green: 0x5d,
    blue: 0xf1,
};
/// `--graphite-950` : le liseré sombre qui garde l'anneau lisible sur fond clair.
const OUTLINE_COLOR: Color = Color {
    red: 0x09,
    green: 0x09,
    blue: 0x0b,
};

const DEFAULT_RADIUS: f32 = 28.0;
const DEFAULT_THICKNESS: f32 = 4.0;
const DEFAULT_OUTLINE_WIDTH: f32 = 2.0;
/// Marge transparente autour du trait, pour que le lissage des bords ne soit pas coupé.
const CANVAS_MARGIN: f32 = 2.0;

/// Carré d'écran, en pixels, dans lequel l'anneau se dessine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub size: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// Rayon du milieu du trait, en pixels.
    pub radius: f32,
    pub thickness: f32,
    /// Largeur du liseré sombre, de chaque côté du trait.
    pub outline_width: f32,
    pub color: Color,
    pub outline_color: Color,
    /// De 0 (invisible) à 1 : appliquée au trait et à son liseré.
    pub opacity: f32,
}

impl Default for Ring {
    fn default() -> Self {
        Self {
            radius: DEFAULT_RADIUS,
            thickness: DEFAULT_THICKNESS,
            outline_width: DEFAULT_OUTLINE_WIDTH,
            color: RING_COLOR,
            outline_color: OUTLINE_COLOR,
            opacity: 1.0,
        }
    }
}

impl Ring {
    /// L'anneau réglé dans les Réglages. Le liseré sombre ne se règle pas : il garde l'anneau lisible.
    pub fn from_appearance(appearance: &RingAppearance) -> Self {
        let [red, green, blue] = appearance.color.rgb();
        Self {
            radius: f32::from(appearance.size) / 2.0,
            thickness: f32::from(appearance.thickness),
            color: Color { red, green, blue },
            opacity: f32::from(appearance.opacity) / 100.0,
            ..Self::default()
        }
    }

    /// Anneau agrandi (ou réduit) d'un facteur : sur un écran à 150 %, `scaled(1.5)` garde
    /// la même taille apparente qu'à 100 %.
    pub fn scaled(&self, factor: f32) -> Self {
        Self {
            radius: self.radius * factor,
            thickness: self.thickness * factor,
            outline_width: self.outline_width * factor,
            ..*self
        }
    }

    /// Côté du carré qui contient l'anneau entier, liseré et marge compris.
    pub fn canvas_size(&self) -> i32 {
        let outer_radius = self.radius + self.thickness / 2.0 + self.outline_width + CANVAS_MARGIN;
        (outer_radius * 2.0).ceil() as i32
    }

    /// Carré à placer à l'écran pour que l'anneau soit centré sur le point donné (le curseur).
    pub fn bounds_around(&self, x: i32, y: i32) -> Bounds {
        let size = self.canvas_size();
        Bounds {
            left: x - size / 2,
            top: y - size / 2,
            size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::settings::domain::appearance::{PaletteColor, RingAppearance};

    #[test]
    fn tutorial_appearance_is_the_original_ring() {
        assert_eq!(
            Ring::from_appearance(&RingAppearance::tutorial()),
            Ring::default()
        );
    }

    #[test]
    fn appearance_sets_size_thickness_color_and_opacity() {
        let ring = Ring::from_appearance(&RingAppearance {
            color: PaletteColor::Bleu,
            size: 32,
            thickness: 6,
            opacity: 40,
        });
        assert_eq!(
            (ring.radius, ring.thickness, ring.opacity),
            (16.0, 6.0, 0.4)
        );
        assert_eq!(
            ring.color,
            Color {
                red: 0x3b,
                green: 0x82,
                blue: 0xf6
            }
        );
        assert_eq!(ring.outline_color, OUTLINE_COLOR);
    }
}
