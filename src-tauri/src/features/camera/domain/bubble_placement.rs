// Où se pose la bulle caméra à la première activation : en bas à droite de la zone de travail de
// l'écran du curseur, à 24 px des bords. Valeurs pures, en pixels physiques du bureau.

/// Diamètre de la bulle à la première activation.
pub const DEFAULT_DIAMETER: u32 = 200;

/// Distance entre la bulle et les bords de la zone de travail.
const EDGE_MARGIN: i32 = 24;

/// La zone de travail d'un écran (hors barre des tâches) : coin haut gauche et taille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

/// Coin haut gauche d'une bulle de ce diamètre, en bas à droite de la zone de travail. On vise la
/// zone de travail plutôt que l'écran entier : la barre des tâches ne doit pas cacher la bulle.
pub fn default_position(area: WorkArea, diameter: u32) -> (i32, i32) {
    let x = area.left + area.width as i32 - diameter as i32 - EDGE_MARGIN;
    let y = area.top + area.height as i32 - diameter as i32 - EDGE_MARGIN;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_position_is_bottom_right_with_a_24_px_margin() {
        let area = WorkArea {
            left: 0,
            top: 0,
            width: 1920,
            height: 1040,
        };
        assert_eq!(default_position(area, DEFAULT_DIAMETER), (1696, 816));
    }

    #[test]
    fn default_position_follows_a_screen_that_is_not_at_the_origin() {
        let area = WorkArea {
            left: -1920,
            top: 100,
            width: 1920,
            height: 1000,
        };
        assert_eq!(default_position(area, DEFAULT_DIAMETER), (-224, 876));
    }
}
