// Les quatre coins où un raccourci envoie la bulle caméra (US-032). Valeurs pures, en pixels physiques du
// bureau : le coin se calcule dans la zone de travail de l'écran de la bulle (hors barre des tâches), à
// la petite marge habituelle du bord, ombre comprise.

use super::bubble_placement::{BubblePlace, EDGE_MARGIN, WorkArea, keep_inside};
use super::bubble_shape::BubbleShape;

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
    fn is_right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }

    fn is_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }

    /// La place de la bulle (même taille, même forme) dans ce coin de `area`, à 24 px des bords, ou plus si
    /// l'ombre (`shadow_margin`) en demande davantage. Une zone plus petite que la bulle la laisse en haut à
    /// gauche plutôt que de la faire sortir.
    pub fn place(
        self,
        shape: BubbleShape,
        diameter: u32,
        area: WorkArea,
        shadow_margin: i32,
    ) -> BubblePlace {
        let gap = i64::from(EDGE_MARGIN.max(shadow_margin));
        let width = i64::from(shape.width_for(diameter));
        let x = if self.is_right() {
            i64::from(area.left) + i64::from(area.width) - width - gap
        } else {
            i64::from(area.left) + gap
        };
        let y = if self.is_bottom() {
            i64::from(area.top) + i64::from(area.height) - i64::from(diameter) - gap
        } else {
            i64::from(area.top) + gap
        };
        let place = BubblePlace {
            x: x as i32,
            y: y as i32,
            diameter,
        };
        keep_inside(place, shape, area, shadow_margin)
    }
}
