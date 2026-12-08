// La forme de la bulle caméra : un disque, un carré ou un rectangle 16:9, ces deux derniers aux angles
// arrondis. Pur calcul : la découpe de la fenêtre (`SetWindowRgn`) et le CSS de la page en tirent la
// même forme. La « taille » de la bulle est sa hauteur ; la largeur en découle de la forme.

use serde::{Deserialize, Serialize};

/// Part de la hauteur que prend le diamètre d'un angle du carré et du rectangle, en pour cent (rayon de 22 %).
const CORNER_PERCENT: u32 = 44;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleShape {
    /// La bulle d'origine, avant les Réglages.
    #[default]
    Round,
    /// Le carré aux angles arrondis (nom gardé de la première version, pour ne pas perdre les choix déjà écrits).
    RoundedSquare,
    /// Le rectangle 16:9 aux angles arrondis.
    Rectangle,
}

impl BubbleShape {
    pub const ALL: [Self; 3] = [Self::Round, Self::RoundedSquare, Self::Rectangle];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::RoundedSquare => "rounded_square",
            Self::Rectangle => "rectangle",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shape| shape.id() == id)
    }

    /// Largeur de la bulle pour une hauteur donnée : la hauteur pour le disque et le carré, 16/9 de la
    /// hauteur pour le rectangle.
    pub fn width_for(self, height: u32) -> u32 {
        match self {
            Self::Rectangle => u32::try_from(u64::from(height) * 16 / 9).unwrap_or(u32::MAX),
            Self::Round | Self::RoundedSquare => height,
        }
    }

    /// Diamètre de l'ellipse qui arrondit chaque angle, pour une bulle de `height` pixels de haut : la
    /// hauteur entière pour un disque, 44 % de la hauteur pour le carré et le rectangle.
    pub fn corner_diameter(self, height: i32) -> i32 {
        match self {
            Self::Round => height,
            Self::RoundedSquare | Self::Rectangle => {
                let height = u32::try_from(height).unwrap_or(0);
                i32::try_from(height * CORNER_PERCENT / 100).unwrap_or(0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_match_the_names_written_in_the_file() {
        for shape in BubbleShape::ALL {
            let written = serde_json::to_string(&shape).unwrap();
            assert_eq!(written, format!("\"{}\"", shape.id()));
            assert_eq!(BubbleShape::from_id(shape.id()), Some(shape));
        }
        assert_eq!(BubbleShape::from_id("triangle"), None);
    }

    #[test]
    fn a_disc_rounds_with_the_whole_side_and_a_rounded_square_with_a_part_of_it() {
        assert_eq!(BubbleShape::Round.corner_diameter(200), 200);
        assert_eq!(BubbleShape::RoundedSquare.corner_diameter(200), 88);
        assert_eq!(BubbleShape::Rectangle.corner_diameter(200), 88);
        assert_eq!(BubbleShape::RoundedSquare.corner_diameter(-5), 0);
    }

    #[test]
    fn only_the_rectangle_is_wider_than_high() {
        assert_eq!(BubbleShape::Round.width_for(240), 240);
        assert_eq!(BubbleShape::RoundedSquare.width_for(240), 240);
        assert_eq!(BubbleShape::Rectangle.width_for(144), 256);
    }
}
