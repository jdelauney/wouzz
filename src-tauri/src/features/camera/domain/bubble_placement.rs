// Où se pose la bulle caméra et quelle taille elle a : en bas à droite de la zone de travail de
// l'écran du curseur à la première activation (24 px des bords), puis là où le créateur l'a laissée.
// Valeurs pures, en pixels physiques du bureau. Le « diamètre » est la taille de la bulle : son
// diamètre si elle est ronde, son côté si elle est carrée, sa hauteur si elle est rectangulaire (la
// largeur en découle, voir `BubbleShape::width_for`).

use serde::{Deserialize, Serialize};

use super::bubble_shape::BubbleShape;

/// Diamètre de la bulle à la première activation.
pub const DEFAULT_DIAMETER: u32 = 200;

/// Plus petit et plus grand diamètre que le créateur peut donner à la bulle.
pub const MIN_DIAMETER: u32 = 120;
pub const MAX_DIAMETER: u32 = 800;

/// Ce que change un cran de molette.
const WHEEL_STEP: u32 = 20;

/// Marge que la fenêtre ajoute autour de la bulle pour son ombre (pixels physiques). La page dessine l'ombre
/// en proportion de cette marge (`bubbleFrame`, `camera-api.ts`) : décalage vers le bas de 0,15 × marge et
/// flou de 0,5 × marge, soit au plus 0,15 + 0,5 = 0,65 × marge hors de la bulle. Ce débord tient dans la
/// marge ; 21 px couvrent le débord de l'ombre d'avant (0,65 × 32 ≈ 21). Si la page change ces
/// proportions, revoir cette valeur.
pub const SHADOW_MARGIN: i32 = 21;

/// La marge à ajouter autour de la bulle : celle de l'ombre si elle est active, sinon rien.
pub fn shadow_margin(has_shadow: bool) -> i32 {
    if has_shadow { SHADOW_MARGIN } else { 0 }
}

/// La marge libre que le maintien dans l'écran garde autour de la bulle : celle de l'ombre, ou rien quand
/// la bulle est collée au bord (l'ombre sort alors de l'écran, côté bord).
pub fn keep_margin(shadow_margin: i32, stick_to_edge: bool) -> i32 {
    if stick_to_edge { 0 } else { shadow_margin }
}

/// Distance entre la bulle et les bords de la zone de travail.
pub const EDGE_MARGIN: i32 = 24;

/// Un rectangle de bureau : la zone de travail d'un écran (hors barre des tâches) ou l'écran
/// entier. Coin haut gauche et taille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

/// La place d'une bulle : coin haut gauche et diamètre (la hauteur). C'est aussi ce qui est gardé dans
/// `settings.json` (champ facultatif `camera_bubble`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BubblePlace {
    pub x: i32,
    pub y: i32,
    pub diameter: u32,
}

impl BubblePlace {
    /// Même place, diamètre ramené entre 120 et 800 px (un fichier modifié à la main peut dire 999).
    pub fn clamped(self) -> Self {
        Self {
            diameter: clamp_diameter(self.diameter),
            ..self
        }
    }

    /// Le centre d'une bulle large de `width` pixels.
    fn center(self, width: u32) -> (i64, i64) {
        (
            i64::from(self.x) + i64::from(width / 2),
            i64::from(self.y) + i64::from(self.diameter / 2),
        )
    }
}

pub fn clamp_diameter(diameter: u32) -> u32 {
    diameter.clamp(MIN_DIAMETER, MAX_DIAMETER)
}

/// Un cran de molette de plus (`grow`) ou de moins : la taille s'arrête à 120 ou 800 px, même si la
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
pub fn resized_around_center(place: BubblePlace, shape: BubbleShape, diameter: u32) -> BubblePlace {
    let after = BubblePlace { diameter, ..place };
    recentered(place, shape.width_for(place.diameter), after, shape)
}

/// La bulle qui prend une autre forme, à la même hauteur et autour du même centre : `old_width` est la
/// largeur qu'elle avait. Peut dépasser de l'écran : `keep_inside` la ramène ensuite.
pub fn reshaped(place: BubblePlace, old_width: u32, shape: BubbleShape) -> BubblePlace {
    recentered(place, old_width, place, shape)
}

/// `after` (même hauteur ou non), décalée pour que son centre reste celui de `before` large de `old_width`.
fn recentered(
    before: BubblePlace,
    old_width: u32,
    after: BubblePlace,
    shape: BubbleShape,
) -> BubblePlace {
    let shift_x = (i64::from(shape.width_for(after.diameter)) - i64::from(old_width)) / 2;
    let shift_y = (i64::from(after.diameter) - i64::from(before.diameter)) / 2;
    BubblePlace {
        x: (i64::from(before.x) - shift_x) as i32,
        y: (i64::from(before.y) - shift_y) as i32,
        diameter: after.diameter,
    }
}

/// La plus grande taille (hauteur) de bulle de cette forme qui tient entière dans `screen`, `margin` pixels
/// libres de chaque côté (l'ombre) : largeur de la forme (`width_for`) et hauteur. Bornée à 120-800 px :
/// un écran minuscule rend 120, la bulle y dépasse alors, `keep_inside` la cale en haut à gauche.
pub fn largest_diameter_fitting(shape: BubbleShape, screen: WorkArea, margin: i32) -> u32 {
    let free_width = i64::from(screen.width) - 2 * i64::from(margin);
    let free_height = i64::from(screen.height) - 2 * i64::from(margin);
    let mut diameter = i64::from(MAX_DIAMETER).min(free_height);
    while diameter > i64::from(MIN_DIAMETER)
        && i64::from(shape.width_for(diameter as u32)) > free_width
    {
        diameter -= 1;
    }
    clamp_diameter(u32::try_from(diameter).unwrap_or(0))
}

/// La bulle ramenée à la plus grande taille qui tient dans `screen` (jamais agrandie), autour de son
/// centre, puis décalée vers l'intérieur : elle reste entière à l'écran, ombre comprise.
pub fn fit_inside(
    place: BubblePlace,
    shape: BubbleShape,
    screen: WorkArea,
    margin: i32,
) -> BubblePlace {
    let diameter = place
        .diameter
        .min(largest_diameter_fitting(shape, screen, margin));
    let sized = if diameter == place.diameter {
        place
    } else {
        resized_around_center(place, shape, diameter)
    };
    keep_inside(sized, shape, screen, margin)
}

/// La bulle ramenée dans `screen`, au moins `margin` pixels des bords (la marge sert à l'ombre). Plus
/// grande que l'écran, elle reste collée en haut à gauche plutôt que de sortir par l'autre côté.
pub fn keep_inside(
    place: BubblePlace,
    shape: BubbleShape,
    screen: WorkArea,
    margin: i32,
) -> BubblePlace {
    let width = i64::from(shape.width_for(place.diameter));
    BubblePlace {
        x: clamp_axis(place.x, width, screen.left, screen.width, margin),
        y: clamp_axis(
            place.y,
            i64::from(place.diameter),
            screen.top,
            screen.height,
            margin,
        ),
        diameter: place.diameter,
    }
}

fn clamp_axis(start: i32, size: i64, screen_start: i32, screen_size: u32, margin: i32) -> i32 {
    let low = i64::from(screen_start) + i64::from(margin);
    let high = i64::from(screen_start) + i64::from(screen_size) - size - i64::from(margin);
    i64::from(start).min(high).max(low) as i32
}

/// Où ouvrir la bulle : la place gardée (diamètre borné) si son centre tombe sur un écran branché,
/// sinon (jamais posée, ou écran débranché depuis) en bas à droite de `default_area`.
pub fn initial_place(
    saved: Option<BubblePlace>,
    shape: BubbleShape,
    screens: &[WorkArea],
    default_area: WorkArea,
) -> BubblePlace {
    let kept = saved.map(BubblePlace::clamped).filter(|place| {
        let center = place.center(shape.width_for(place.diameter));
        screens.iter().any(|screen| screen.contains(center))
    });
    kept.unwrap_or_else(|| {
        let diameter = saved.map_or(DEFAULT_DIAMETER, |place| clamp_diameter(place.diameter));
        let (x, y) = default_position(default_area, shape.width_for(diameter), diameter);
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

/// Coin haut gauche d'une bulle de cette taille, en bas à droite de la zone de travail. On vise la
/// zone de travail plutôt que l'écran entier : la barre des tâches ne doit pas cacher la bulle.
pub fn default_position(area: WorkArea, width: u32, height: u32) -> (i32, i32) {
    let x = area.left + area.width as i32 - width as i32 - EDGE_MARGIN;
    let y = area.top + area.height as i32 - height as i32 - EDGE_MARGIN;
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
        assert_eq!(
            default_position(area, DEFAULT_DIAMETER, DEFAULT_DIAMETER),
            (1696, 816)
        );
    }

    #[test]
    fn default_position_follows_a_screen_that_is_not_at_the_origin() {
        let area = WorkArea {
            left: -1920,
            top: 100,
            width: 1920,
            height: 1000,
        };
        assert_eq!(
            default_position(area, DEFAULT_DIAMETER, DEFAULT_DIAMETER),
            (-224, 876)
        );
    }

    fn screen() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            width: 1920,
            height: 1080,
        }
    }

    // US-038 – « La taille reste entre 120 et 800 px »
    #[test]
    fn wheel_keeps_the_diameter_between_120_and_800_px() {
        let mut diameter = DEFAULT_DIAMETER;
        for _ in 0..50 {
            diameter = wheel_diameter(diameter, true);
        }
        assert_eq!(diameter, 800);
        for _ in 0..50 {
            diameter = wheel_diameter(diameter, false);
        }
        assert_eq!(diameter, 120);
        assert_eq!(wheel_diameter(200, true), 220);
    }

    // US-038 – la jauge envoie un nombre, le cœur le borne
    #[test]
    fn a_size_sent_by_the_page_is_bounded_to_120_800_px() {
        assert_eq!(clamp_diameter(999), 800);
        assert_eq!(clamp_diameter(50), 120);
        assert_eq!(clamp_diameter(600), 600);
    }

    #[test]
    fn resizing_keeps_the_center() {
        let place = BubblePlace {
            x: 100,
            y: 100,
            diameter: 200,
        };
        let grown = resized_around_center(place, BubbleShape::Round, 300);
        assert_eq!((grown.x, grown.y, grown.diameter), (50, 50, 300));
        assert_eq!(grown.center(300), place.center(200));
    }

    #[test]
    fn saved_place_on_a_screen_is_kept_with_a_bounded_diameter() {
        let saved = BubblePlace {
            x: 50,
            y: 60,
            diameter: 999,
        };
        let place = initial_place(Some(saved), BubbleShape::Round, &[screen()], screen());
        assert_eq!(
            place,
            BubblePlace {
                x: 50,
                y: 60,
                diameter: 800
            }
        );
    }

    #[test]
    fn saved_place_from_before_800_px_opens_at_its_size() {
        let saved = BubblePlace {
            x: 50,
            y: 60,
            diameter: 400,
        };
        let place = initial_place(Some(saved), BubbleShape::Round, &[screen()], screen());
        assert_eq!(place.diameter, 400);
    }

    // US-038 – « Rectangle trop large pour l'écran » : 16:9 de 800 px sur 1280 px de large
    #[test]
    fn a_wide_rectangle_is_brought_down_to_the_screen_width() {
        let small = WorkArea {
            left: 0,
            top: 0,
            width: 1280,
            height: 1000,
        };
        // 1280 / (16/9) = 720 ; avec 21 px d'ombre de chaque côté : (1280 - 42) × 9 / 16 = 696
        assert_eq!(
            largest_diameter_fitting(BubbleShape::Rectangle, small, 0),
            720
        );
        assert_eq!(
            largest_diameter_fitting(BubbleShape::Rectangle, small, 21),
            696
        );
        assert_eq!(largest_diameter_fitting(BubbleShape::Round, small, 0), 800);
    }

    #[test]
    fn a_round_bubble_is_limited_by_the_screen_height_with_the_shadow() {
        let small = WorkArea {
            left: 0,
            top: 0,
            width: 1920,
            height: 700,
        };
        assert_eq!(largest_diameter_fitting(BubbleShape::Round, small, 0), 700);
        assert_eq!(largest_diameter_fitting(BubbleShape::Round, small, 21), 658);
    }

    // US-038 – « Bulle près du bord droit agrandie au maximum »
    #[test]
    fn a_big_bubble_near_the_right_edge_is_shifted_inside() {
        let place = BubblePlace {
            x: 1800,
            y: 100,
            diameter: 800,
        };
        let fitted = fit_inside(place, BubbleShape::Round, screen(), 21);
        assert_eq!(fitted.diameter, 800);
        assert_eq!(fitted.x, 1920 - 800 - 21);
        assert_eq!(fitted.y, 100);
    }

    #[test]
    fn a_bubble_too_big_for_the_screen_is_reduced_around_its_center_then_kept_inside() {
        let small = WorkArea {
            left: 0,
            top: 0,
            width: 1280,
            height: 1000,
        };
        let place = BubblePlace {
            x: 100,
            y: 100,
            diameter: 800,
        };
        let fitted = fit_inside(place, BubbleShape::Rectangle, small, 0);
        assert_eq!(fitted.diameter, 720);
        assert!(fitted.x >= 0 && fitted.x + 1280 <= 1280);
        // Une bulle déjà plus petite que l'écran n'est jamais agrandie.
        let little = BubblePlace {
            diameter: 300,
            ..place
        };
        assert_eq!(fit_inside(little, BubbleShape::Rectangle, small, 0), little);
    }

    // US-011 – « place hors écran ramenée » : écran débranché depuis le dernier lancement
    #[test]
    fn saved_place_off_every_screen_goes_back_to_the_default_place() {
        let saved = BubblePlace {
            x: -3000,
            y: 40,
            diameter: 300,
        };
        let place = initial_place(Some(saved), BubbleShape::Round, &[screen()], screen());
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
        let place = initial_place(None, BubbleShape::Round, &[screen()], screen());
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
