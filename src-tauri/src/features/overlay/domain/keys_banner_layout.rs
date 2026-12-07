// Où le bandeau des touches se pose sur l'écran : la zone utile d'un écran, le côté choisi pour le
// bandeau dans sa surface, et le coin où poser la surface. Pur calcul, sans Windows. Ré-exporté par
// `keys_banner`, dont le chemin d'import reste valable.

use crate::features::settings::domain::appearance::KeysPosition;

/// La zone utile d'un écran, en pixels de l'écran virtuel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Où le bandeau se range dans sa surface, selon la position choisie : à gauche, à droite ou au centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Align {
    pub fn of(position: KeysPosition) -> Self {
        match position {
            KeysPosition::BottomLeft => Self::Left,
            KeysPosition::BottomRight => Self::Right,
            KeysPosition::BottomCenter | KeysPosition::TopCenter => Self::Center,
        }
    }

    /// Abscisse du bord gauche d'un bandeau de `width` dans une surface de `canvas_width`.
    pub fn left_in(self, canvas_width: f32, width: f32) -> f32 {
        match self {
            Self::Left => 0.0,
            Self::Center => (canvas_width - width) / 2.0,
            Self::Right => canvas_width - width,
        }
    }
}

/// Coin haut gauche où poser la surface (largeur `size.0`, hauteur `size.1`) dans la zone utile `area`,
/// à `margin` pixels du bord le plus proche. Le bandeau est rangé dans sa surface selon `Align::of`.
pub fn surface_corner(
    position: KeysPosition,
    area: ScreenArea,
    size: (i32, i32),
    margin: i32,
) -> (i32, i32) {
    let left = match Align::of(position) {
        Align::Left => area.left + margin,
        Align::Center => area.left + (area.right - area.left - size.0) / 2,
        Align::Right => area.right - margin - size.0,
    };
    let top = match position {
        KeysPosition::TopCenter => area.top + margin,
        _ => area.bottom - margin - size.1,
    };
    (left, top)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: ScreenArea = ScreenArea {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };

    #[test]
    fn bottom_center_is_the_original_place() {
        let corner = surface_corner(KeysPosition::BottomCenter, AREA, (760, 80), 40);
        assert_eq!(corner, ((1920 - 760) / 2, 1040 - 40 - 80));
    }

    #[test]
    fn each_position_sticks_to_its_edge() {
        let size = (760, 80);
        assert_eq!(
            surface_corner(KeysPosition::BottomLeft, AREA, size, 40),
            (40, 920)
        );
        assert_eq!(
            surface_corner(KeysPosition::BottomRight, AREA, size, 40),
            (1920 - 40 - 760, 920)
        );
        assert_eq!(
            surface_corner(KeysPosition::TopCenter, AREA, size, 40),
            (580, 40)
        );
    }

    #[test]
    fn the_pill_is_placed_in_its_surface_toward_the_chosen_side() {
        assert_eq!(
            Align::of(KeysPosition::BottomLeft).left_in(760.0, 200.0),
            0.0
        );
        assert_eq!(
            Align::of(KeysPosition::BottomRight).left_in(760.0, 200.0),
            560.0
        );
        assert_eq!(
            Align::of(KeysPosition::TopCenter).left_in(760.0, 200.0),
            280.0
        );
    }
}
