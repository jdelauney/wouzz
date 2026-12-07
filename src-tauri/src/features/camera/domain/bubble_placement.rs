// Où se pose la bulle caméra et quelle taille elle a : en bas à droite de la zone de travail de
// l'écran du curseur à la première activation (24 px des bords), puis là où le créateur l'a laissée.
// Valeurs pures, en pixels physiques du bureau.

use serde::{Deserialize, Serialize};

/// Diamètre de la bulle à la première activation.
pub const DEFAULT_DIAMETER: u32 = 200;

/// Plus petit et plus grand diamètre que le créateur peut donner à la bulle.
pub const MIN_DIAMETER: u32 = 120;
pub const MAX_DIAMETER: u32 = 400;

/// Ce que change un cran de molette.
const WHEEL_STEP: u32 = 20;

/// Distance entre la bulle et les bords de la zone de travail.
const EDGE_MARGIN: i32 = 24;

/// Un rectangle de bureau : la zone de travail d'un écran (hors barre des tâches) ou l'écran
/// entier. Coin haut gauche et taille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

/// La place d'une bulle : coin haut gauche et diamètre. C'est aussi ce qui est gardé dans
/// `settings.json` (champ facultatif `camera_bubble`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BubblePlace {
    pub x: i32,
    pub y: i32,
    pub diameter: u32,
}

impl BubblePlace {
    /// Même place, diamètre ramené entre 120 et 400 px (un fichier modifié à la main peut dire 999).
    pub fn clamped(self) -> Self {
        Self {
            diameter: clamp_diameter(self.diameter),
            ..self
        }
    }

    fn center(self) -> (i64, i64) {
        let half = i64::from(self.diameter / 2);
        (i64::from(self.x) + half, i64::from(self.y) + half)
    }
}

pub fn clamp_diameter(diameter: u32) -> u32 {
    diameter.clamp(MIN_DIAMETER, MAX_DIAMETER)
}

/// Un cran de molette de plus (`grow`) ou de moins : la taille s'arrête à 120 ou 400 px, même si la
/// molette tourne vite.
pub fn wheel_diameter(current: u32, grow: bool) -> u32 {
    let current = clamp_diameter(current);
    let next = if grow {
        current.saturating_add(WHEEL_STEP)
    } else {
        current.saturating_sub(WHEEL_STEP)
    };
    clamp_diameter(next)
}

/// La bulle au nouveau diamètre, autour du même centre.
pub fn resized_around_center(place: BubblePlace, diameter: u32) -> BubblePlace {
    let shift = (i64::from(diameter) - i64::from(place.diameter)) / 2;
    BubblePlace {
        x: (i64::from(place.x) - shift) as i32,
        y: (i64::from(place.y) - shift) as i32,
        diameter,
    }
}

/// Où ouvrir la bulle : la place gardée (diamètre borné) si son centre tombe sur un écran branché,
/// sinon (jamais posée, ou écran débranché depuis) en bas à droite de `default_area`.
pub fn initial_place(
    saved: Option<BubblePlace>,
    screens: &[WorkArea],
    default_area: WorkArea,
) -> BubblePlace {
    let kept = saved
        .map(BubblePlace::clamped)
        .filter(|place| screens.iter().any(|screen| screen.contains(place.center())));
    kept.unwrap_or_else(|| {
        let diameter = saved.map_or(DEFAULT_DIAMETER, |place| clamp_diameter(place.diameter));
        let (x, y) = default_position(default_area, diameter);
        BubblePlace { x, y, diameter }
    })
}

impl WorkArea {
    fn contains(self, (x, y): (i64, i64)) -> bool {
        let (left, top) = (i64::from(self.left), i64::from(self.top));
        x >= left
            && y >= top
            && x < left + i64::from(self.width)
            && y < top + i64::from(self.height)
    }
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

    fn screen() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            width: 1920,
            height: 1080,
        }
    }

    // US-011 – « La taille de la bulle reste entre 120 et 400 px »
    #[test]
    fn wheel_keeps_the_diameter_between_120_and_400_px() {
        let mut diameter = DEFAULT_DIAMETER;
        for _ in 0..50 {
            diameter = wheel_diameter(diameter, true);
        }
        assert_eq!(diameter, 400);
        for _ in 0..50 {
            diameter = wheel_diameter(diameter, false);
        }
        assert_eq!(diameter, 120);
        assert_eq!(wheel_diameter(200, true), 220);
    }

    #[test]
    fn resizing_keeps_the_center() {
        let place = BubblePlace {
            x: 100,
            y: 100,
            diameter: 200,
        };
        let grown = resized_around_center(place, 300);
        assert_eq!((grown.x, grown.y, grown.diameter), (50, 50, 300));
        assert_eq!(grown.center(), place.center());
    }

    #[test]
    fn saved_place_on_a_screen_is_kept_with_a_bounded_diameter() {
        let saved = BubblePlace {
            x: 50,
            y: 60,
            diameter: 999,
        };
        let place = initial_place(Some(saved), &[screen()], screen());
        assert_eq!(
            place,
            BubblePlace {
                x: 50,
                y: 60,
                diameter: 400
            }
        );
    }

    // US-011 – « place hors écran ramenée » : écran débranché depuis le dernier lancement
    #[test]
    fn saved_place_off_every_screen_goes_back_to_the_default_place() {
        let saved = BubblePlace {
            x: -3000,
            y: 40,
            diameter: 300,
        };
        let place = initial_place(Some(saved), &[screen()], screen());
        assert_eq!(
            place,
            BubblePlace {
                x: 1596,
                y: 756,
                diameter: 300
            }
        );
    }

    #[test]
    fn no_saved_place_means_bottom_right_at_200_px() {
        let place = initial_place(None, &[screen()], screen());
        assert_eq!(
            place,
            BubblePlace {
                x: 1696,
                y: 856,
                diameter: 200
            }
        );
    }
}
