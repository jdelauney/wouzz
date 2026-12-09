// Les six formes d'une annotation (US-030) et leur géométrie, en pur calcul : zone inscrite d'un
// rectangle ou d'une ellipse (dans tous les sens du glisser), pointe d'une flèche bornée par sa
// longueur, rayon des coins. Le dessin Direct2D n'a plus qu'à les tracer.

use serde::{Deserialize, Serialize};

use super::annotation::StrokePoint;

/// Codes de touche Windows de « 1 » à « 6 », rangée du haut puis pavé numérique : ces touches choisissent
/// les formes dans l'ordre.
const VK_DIGIT_1: u32 = 0x31;
const VK_DIGIT_6: u32 = 0x36;
const VK_NUMPAD_1: u32 = 0x61;
const VK_NUMPAD_6: u32 = 0x66;
/// Longueur de la pointe d'une flèche : un multiple de l'épaisseur, jamais sous ce minimum (pixels).
const HEAD_PER_THICKNESS: f32 = 4.0;
const HEAD_MIN_LENGTH: f32 = 14.0;
/// Demi-ouverture de la pointe (degrés).
const HEAD_HALF_ANGLE: f32 = 28.0;
/// Rayon des coins d'un rectangle arrondi : un multiple de l'épaisseur.
const CORNER_PER_THICKNESS: f32 = 3.0;

/// La forme d'une annotation. Les noms écrits (`settings.json`) sont ceux de `serde`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationShape {
    #[default]
    Free,
    Line,
    Arrow,
    Rectangle,
    RoundedRectangle,
    Ellipse,
}

impl AnnotationShape {
    /// Les six formes, dans l'ordre des touches 1 à 6.
    pub const ALL: [Self; 6] = [
        Self::Free,
        Self::Line,
        Self::Arrow,
        Self::Rectangle,
        Self::RoundedRectangle,
        Self::Ellipse,
    ];

    /// La forme que choisit cette touche (« 1 » à « 6 », rangée du haut ou pavé numérique), s'il y en a une.
    pub fn from_key(virtual_key: u32) -> Option<Self> {
        let index = match virtual_key {
            VK_DIGIT_1..=VK_DIGIT_6 => virtual_key - VK_DIGIT_1,
            VK_NUMPAD_1..=VK_NUMPAD_6 => virtual_key - VK_NUMPAD_1,
            _ => return None,
        };
        Self::ALL.get(index as usize).copied()
    }

    /// Rang de la forme (0 à 5) : sert à la garder dans un entier partagé sans verrou.
    pub fn index(self) -> u8 {
        Self::ALL
            .iter()
            .position(|shape| *shape == self)
            .unwrap_or(0) as u8
    }

    /// Réciproque de `index` ; un rang inconnu donne la forme libre.
    pub fn from_index(index: u8) -> Self {
        Self::ALL
            .get(usize::from(index))
            .copied()
            .unwrap_or_default()
    }

    /// Le tracé libre suit tous les points ; les autres formes n'ont que deux points (appui, courant).
    pub fn is_free(self) -> bool {
        self == Self::Free
    }
}

/// Une zone rectangulaire du bureau, coin haut gauche et coin bas droit (`left <= right`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl PixelRect {
    /// La zone parcourue du point d'appui au point courant, quel que soit le sens du glisser.
    pub fn inscribed(from: StrokePoint, to: StrokePoint) -> Self {
        Self {
            left: from.x.min(to.x) as f32,
            top: from.y.min(to.y) as f32,
            right: from.x.max(to.x) as f32,
            bottom: from.y.max(to.y) as f32,
        }
    }

    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// Rayon des coins arrondis : proportionné à l'épaisseur, sans dépasser la moitié du petit côté.
    pub fn corner_radius(&self, thickness: f32) -> f32 {
        (thickness * CORNER_PER_THICKNESS)
            .min(self.width() / 2.0)
            .min(self.height() / 2.0)
    }
}

/// Les deux extrémités libres de la pointe d'une flèche (la troisième est l'arrivée du trait).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowHead {
    pub wings: [(f32, f32); 2],
}

/// Pointe de la flèche qui va de `start` à `end`. Sa longueur est bornée par celle du trait : une
/// flèche très courte garde une pointe lisible qui ne dépasse jamais le point d'appui.
/// `None` si les deux points sont confondus.
pub fn arrow_head(start: StrokePoint, end: StrokePoint, thickness: f32) -> Option<ArrowHead> {
    let (back_x, back_y) = ((start.x - end.x) as f32, (start.y - end.y) as f32);
    let length = back_x.hypot(back_y);
    if length == 0.0 {
        return None;
    }
    let head = (thickness * HEAD_PER_THICKNESS)
        .max(HEAD_MIN_LENGTH)
        .min(length);
    let (unit_x, unit_y) = (back_x / length, back_y / length);
    let wing = |angle: f32| {
        let (sin, cos) = angle.to_radians().sin_cos();
        (
            end.x as f32 + head * (unit_x * cos - unit_y * sin),
            end.y as f32 + head * (unit_x * sin + unit_y * cos),
        )
    };
    Some(ArrowHead {
        wings: [wing(HEAD_HALF_ANGLE), wing(-HEAD_HALF_ANGLE)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numpad_one_to_six_choose_the_shapes_like_the_top_row() {
        for (offset, shape) in AnnotationShape::ALL.into_iter().enumerate() {
            assert_eq!(
                AnnotationShape::from_key(VK_NUMPAD_1 + offset as u32),
                Some(shape)
            );
        }
        assert_eq!(AnnotationShape::from_key(0x60), None);
        assert_eq!(AnnotationShape::from_key(0x67), None);
    }
}
