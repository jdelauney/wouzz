// La forme de la bulle caméra : un disque ou un carré aux angles arrondis. Pur calcul : la découpe de
// la fenêtre (`SetWindowRgn`) et le CSS de la page en tirent la même forme.

use serde::{Deserialize, Serialize};

/// Part du côté que prend le diamètre d'un angle du carré arrondi, en pour cent (rayon de 22 %).
const CORNER_PERCENT: u32 = 44;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleShape {
    /// La bulle d'origine, avant les Réglages.
    #[default]
    Round,
    RoundedSquare,
}

impl BubbleShape {
    pub const ALL: [Self; 2] = [Self::Round, Self::RoundedSquare];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::RoundedSquare => "rounded_square",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shape| shape.id() == id)
    }

    /// Diamètre de l'ellipse qui arrondit chaque angle, pour une bulle de `side` pixels de côté : le
    /// côté entier pour un disque, 44 % du côté pour un carré arrondi.
    pub fn corner_diameter(self, side: i32) -> i32 {
        match self {
            Self::Round => side,
            Self::RoundedSquare => {
                let side = u32::try_from(side).unwrap_or(0);
                i32::try_from(side * CORNER_PERCENT / 100).unwrap_or(0)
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
        assert_eq!(BubbleShape::RoundedSquare.corner_diameter(-5), 0);
    }
}
