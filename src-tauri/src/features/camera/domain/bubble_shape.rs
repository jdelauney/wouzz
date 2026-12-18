// La forme de la bulle caméra : un disque, un carré ou un rectangle 16:9, ces deux derniers aux angles
// arrondis. Pur calcul : la découpe de la fenêtre (`SetWindowRgn`) et le CSS de la page en tirent la
// même forme. La « taille » de la bulle est sa hauteur ; la largeur en découle de la forme.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Arrondi des coins avant les Réglages, en pour cent du plus petit côté (diamètre d'angle ; rayon de 22 %).
pub const DEFAULT_CORNER_PERCENT: u16 = 44;

/// Les proportions (largeur : hauteur) du portrait : une liste fermée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortraitRatio {
    #[serde(rename = "4_5")]
    FourFifths,
    /// La proportion de départ, comme dans le préréglage « Tutoriel ».
    #[default]
    #[serde(rename = "3_4")]
    ThreeFourths,
    #[serde(rename = "9_16")]
    NineSixteenths,
}

impl PortraitRatio {
    pub const ALL: [Self; 3] = [Self::FourFifths, Self::ThreeFourths, Self::NineSixteenths];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::FourFifths => "4_5",
            Self::ThreeFourths => "3_4",
            Self::NineSixteenths => "9_16",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ratio| ratio.id() == id)
    }

    /// Largeur du portrait pour une hauteur donnée.
    fn width_for(self, height: u32) -> u32 {
        let (width, high) = match self {
            Self::FourFifths => (4, 5),
            Self::ThreeFourths => (3, 4),
            Self::NineSixteenths => (9, 16),
        };
        u32::try_from(u64::from(height) * width / high).unwrap_or(u32::MAX)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleShape {
    /// La bulle d'origine, avant les Réglages.
    #[default]
    Round,
    /// Le carré aux angles arrondis (nom gardé de la première version, pour ne pas perdre les choix déjà écrits).
    RoundedSquare,
    /// Le rectangle 16:9 aux angles arrondis.
    Rectangle,
    /// Le portrait aux angles arrondis, dans la proportion donnée. Dans le fichier et sur le fil, la forme
    /// s'écrit « portrait » sans proportion (gardée à part dans les Réglages) : voir `with_portrait_ratio`.
    Portrait(PortraitRatio),
}

impl BubbleShape {
    pub const ALL: [Self; 4] = [
        Self::Round,
        Self::RoundedSquare,
        Self::Rectangle,
        Self::Portrait(PortraitRatio::ThreeFourths),
    ];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::RoundedSquare => "rounded_square",
            Self::Rectangle => "rectangle",
            Self::Portrait(_) => "portrait",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shape| shape.id() == id)
    }

    /// La forme avec la proportion du réglage : seul le portrait la prend, les autres formes la gardent de côté.
    pub fn with_portrait_ratio(self, ratio: PortraitRatio) -> Self {
        match self {
            Self::Portrait(_) => Self::Portrait(ratio),
            other => other,
        }
    }

    /// Largeur de la bulle pour une hauteur donnée : la hauteur pour le disque et le carré, 16/9 de la
    /// hauteur pour le rectangle, la proportion choisie de la hauteur pour le portrait.
    pub fn width_for(self, height: u32) -> u32 {
        match self {
            Self::Rectangle => u32::try_from(u64::from(height) * 16 / 9).unwrap_or(u32::MAX),
            Self::Portrait(ratio) => ratio.width_for(height),
            Self::Round | Self::RoundedSquare => height,
        }
    }

    /// Diamètre de l'ellipse qui arrondit chaque angle, pour une bulle de `width` sur `height` pixels : le
    /// côté entier pour un disque, `corner_percent` % du plus petit côté pour les autres formes (0 : coins
    /// droits ; 100 : les côtés courts en demi-cercle). La page calcule le même rayon : plus petit côté ×
    /// arrondi / 200 (`bubbleFrame`).
    pub fn corner_diameter(self, width: i32, height: i32, corner_percent: u16) -> i32 {
        match self {
            Self::Round => height,
            Self::RoundedSquare | Self::Rectangle | Self::Portrait(_) => {
                let shorter = u32::try_from(width.min(height)).unwrap_or(0);
                let percent = u32::from(corner_percent.min(100));
                i32::try_from(shorter * percent / 100).unwrap_or(0)
            }
        }
    }
}

impl Serialize for BubbleShape {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for BubbleShape {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        Self::from_id(&id)
            .ok_or_else(|| serde::de::Error::custom(format!("forme de bulle inconnue : {id}")))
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
        let default = DEFAULT_CORNER_PERCENT;
        assert_eq!(BubbleShape::Round.corner_diameter(200, 200, default), 200);
        assert_eq!(BubbleShape::Round.corner_diameter(200, 200, 0), 200);
        assert_eq!(
            BubbleShape::RoundedSquare.corner_diameter(200, 200, default),
            88
        );
        assert_eq!(
            BubbleShape::Rectangle.corner_diameter(356, 200, default),
            88
        );
        assert_eq!(
            BubbleShape::RoundedSquare.corner_diameter(-5, -5, default),
            0
        );
    }

    #[test]
    fn the_corner_percent_goes_from_straight_corners_to_half_circle_short_sides() {
        let portrait = BubbleShape::Portrait(PortraitRatio::NineSixteenths);
        for (shape, width, height, shorter) in [
            (BubbleShape::RoundedSquare, 200, 200, 200),
            (BubbleShape::Rectangle, 356, 200, 200),
            (portrait, 112, 200, 112),
        ] {
            assert_eq!(shape.corner_diameter(width, height, 0), 0);
            assert_eq!(shape.corner_diameter(width, height, 100), shorter);
            assert_eq!(shape.corner_diameter(width, height, 250), shorter);
        }
    }

    #[test]
    fn a_portrait_rounds_with_a_part_of_its_width_not_its_height() {
        let portrait = BubbleShape::Portrait(PortraitRatio::ThreeFourths);
        assert_eq!(
            portrait.corner_diameter(150, 200, DEFAULT_CORNER_PERCENT),
            66
        );
    }

    #[test]
    fn a_portrait_is_as_wide_as_its_ratio_says_and_keeps_the_ratio_apart_in_the_file() {
        let width_of = |ratio: PortraitRatio| BubbleShape::Portrait(ratio).width_for(400);
        assert_eq!(width_of(PortraitRatio::FourFifths), 320);
        assert_eq!(width_of(PortraitRatio::ThreeFourths), 300);
        assert_eq!(width_of(PortraitRatio::NineSixteenths), 225);
        assert_eq!(
            BubbleShape::Portrait(PortraitRatio::NineSixteenths).width_for(120),
            67
        );
        let written = serde_json::to_string(&BubbleShape::Portrait(PortraitRatio::FourFifths));
        assert_eq!(written.unwrap(), "\"portrait\"");
        let wanted = BubbleShape::Portrait(PortraitRatio::NineSixteenths);
        let shape = BubbleShape::from_id("portrait").unwrap();
        assert_eq!(
            shape.with_portrait_ratio(PortraitRatio::NineSixteenths),
            wanted
        );
        assert_eq!(
            BubbleShape::Round.with_portrait_ratio(PortraitRatio::NineSixteenths),
            BubbleShape::Round
        );
        assert_eq!(PortraitRatio::from_id("1_1"), None);
    }

    #[test]
    fn only_the_rectangle_is_wider_than_high() {
        assert_eq!(BubbleShape::Round.width_for(240), 240);
        assert_eq!(BubbleShape::RoundedSquare.width_for(240), 240);
        assert_eq!(BubbleShape::Rectangle.width_for(144), 256);
    }
}
