// Les quatre coins où un raccourci envoie la bulle caméra (US-032). Valeurs pures, en pixels physiques du
// bureau : le coin se calcule dans la zone de travail de l'écran de la bulle (hors barre des tâches), à
// la petite marge habituelle du bord, ombre comprise, ou contre les bords, sans marge, quand « Coller au
// bord » est coché (US-038).

use super::bubble_placement::{
    BubblePlace, EDGE_MARGIN, WorkArea, keep_inside, keep_margin, largest_diameter_fitting,
};
use super::bubble_shape::BubbleShape;

/// Écart toléré, en pixels, pour reconnaître une bulle posée dans un coin.
const CORNER_TOLERANCE: i32 = 2;

/// Un coin de l'écran, dans l'ordre de lecture : 1 en haut à gauche, 2 en haut à droite, 3 en bas à
/// gauche, 4 en bas à droite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl BubbleCorner {
    const ALL: [Self; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    fn is_right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }

    fn is_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }

    /// La place de la bulle (même forme) dans ce coin de `area`, à 24 px des bords, ou plus si l'ombre
    /// (`shadow_margin`) en demande davantage ; contre les bords, sans marge, si `is_stuck`. Une bulle trop
    /// grande pour la zone est ramenée à la plus grande taille qui tient ; une zone plus petite que la taille
    /// minimale laisse la bulle en haut à gauche plutôt que de la faire sortir.
    pub fn place(
        self,
        shape: BubbleShape,
        diameter: u32,
        area: WorkArea,
        shadow_margin: i32,
        is_stuck: bool,
    ) -> BubblePlace {
        let keep = keep_margin(shadow_margin, is_stuck);
        let gap = if is_stuck {
            0
        } else {
            EDGE_MARGIN.max(shadow_margin)
        };
        let diameter = diameter.min(largest_diameter_fitting(shape, area, keep));
        let width = i64::from(shape.width_for(diameter));
        let x = if self.is_right() {
            i64::from(area.left) + i64::from(area.width) - width - i64::from(gap)
        } else {
            i64::from(area.left) + i64::from(gap)
        };
        let y = if self.is_bottom() {
            i64::from(area.top) + i64::from(area.height) - i64::from(diameter) - i64::from(gap)
        } else {
            i64::from(area.top) + i64::from(gap)
        };
        let place = BubblePlace {
            x: x as i32,
            y: y as i32,
            diameter,
        };
        keep_inside(place, shape, area, keep)
    }

    /// Le coin où est posée cette bulle, à 2 px près, selon la marge qu'elle avait (`shadow_margin`,
    /// `is_stuck` : les réglages d'avant) ; `None` si elle est ailleurs.
    pub fn recognise(
        place: BubblePlace,
        shape: BubbleShape,
        area: WorkArea,
        shadow_margin: i32,
        is_stuck: bool,
    ) -> Option<Self> {
        Self::ALL.into_iter().find(|corner| {
            let cornered = corner.place(shape, place.diameter, area, shadow_margin, is_stuck);
            (cornered.x - place.x).abs() <= CORNER_TOLERANCE
                && (cornered.y - place.y).abs() <= CORNER_TOLERANCE
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> WorkArea {
        WorkArea {
            left: 100,
            top: 50,
            width: 1920,
            height: 1040,
        }
    }

    fn at(x: i32, y: i32) -> BubblePlace {
        BubblePlace {
            x,
            y,
            diameter: 200,
        }
    }

    // US-038 – « Raccourci de coin avec Coller au bord coché » : sans ombre et avec ombre, sans marge
    #[test]
    fn a_stuck_bubble_touches_both_edges_of_each_corner() {
        for shadow_margin in [0, 21] {
            let place = |corner: BubbleCorner| {
                corner.place(BubbleShape::Round, 200, area(), shadow_margin, true)
            };
            assert_eq!(place(BubbleCorner::TopLeft), at(100, 50));
            assert_eq!(place(BubbleCorner::TopRight), at(1820, 50));
            assert_eq!(place(BubbleCorner::BottomLeft), at(100, 890));
            assert_eq!(place(BubbleCorner::BottomRight), at(1820, 890));
        }
    }

    #[test]
    fn an_unstuck_bubble_keeps_the_usual_margin() {
        let place = |corner: BubbleCorner, shadow| {
            corner.place(BubbleShape::Round, 200, area(), shadow, false)
        };
        assert_eq!(place(BubbleCorner::TopLeft, 0), at(124, 74));
        assert_eq!(place(BubbleCorner::BottomRight, 21), at(1796, 866));
        assert_eq!(place(BubbleCorner::BottomRight, 40).x, 1780);
    }

    // US-038 – une bulle de 800 px plus grande que son écran est ramenée
    #[test]
    fn a_bubble_too_big_for_the_area_is_reduced_in_the_corner() {
        let small = WorkArea {
            height: 700,
            ..area()
        };
        let place = BubbleCorner::BottomLeft.place(BubbleShape::Round, 800, small, 0, true);
        assert_eq!((place.diameter, place.y), (700, 50));
    }

    // US-038 – « Cocher l'option recolle aussitôt une bulle posée dans un coin »
    #[test]
    fn a_bubble_in_a_corner_is_recognised_within_two_pixels() {
        let recognise = |place, is_stuck| {
            BubbleCorner::recognise(place, BubbleShape::Round, area(), 0, is_stuck)
        };
        assert_eq!(
            recognise(at(1796, 866), false),
            Some(BubbleCorner::BottomRight)
        );
        assert_eq!(
            recognise(at(1797, 865), false),
            Some(BubbleCorner::BottomRight)
        );
        assert_eq!(
            recognise(at(1820, 890), true),
            Some(BubbleCorner::BottomRight)
        );
        assert_eq!(recognise(at(124, 74), false), Some(BubbleCorner::TopLeft));
        assert_eq!(recognise(at(1796, 74), false), Some(BubbleCorner::TopRight));
        assert_eq!(
            recognise(at(124, 866), false),
            Some(BubbleCorner::BottomLeft)
        );
    }

    // US-038 – une bulle de coin agrandie reste dans son coin de la zone de travail (barre des tâches épargnée)
    #[test]
    fn a_cornered_bubble_stays_in_its_corner_when_resized() {
        for is_stuck in [false, true] {
            let before =
                BubbleCorner::BottomRight.place(BubbleShape::Round, 200, area(), 0, is_stuck);
            let corner = BubbleCorner::recognise(before, BubbleShape::Round, area(), 0, is_stuck)
                .expect("la bulle est dans un coin");
            let after = corner.place(BubbleShape::Round, 800, area(), 0, is_stuck);
            let gap = if is_stuck { 0 } else { 24 };
            assert_eq!(after.diameter, 800);
            assert_eq!(after.y + 800, 50 + 1040 - gap);
            assert_eq!(after.x + 800, 100 + 1920 - gap);
        }
    }

    #[test]
    fn a_bubble_elsewhere_is_not_a_corner_bubble() {
        let recognise = |place, is_stuck| {
            BubbleCorner::recognise(place, BubbleShape::Round, area(), 0, is_stuck)
        };
        assert_eq!(recognise(at(900, 400), false), None);
        assert_eq!(recognise(at(1790, 866), false), None);
        // Posée à la marge de 24 px alors que l'option est déjà cochée : ce n'est pas un coin collé.
        assert_eq!(recognise(at(1796, 866), true), None);
    }
}
