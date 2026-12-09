// La bulle caméra pendant le zoom en direct. La loupe plein écran de Windows grossit tout l'affichage, bulle
// comprise : pour que la bulle garde à l'écran sa taille et sa place normales, sa fenêtre est réduite du
// grossissement et placée là où la loupe la ramènera à sa place normale. Règle pure, en pixels physiques
// du bureau, sans Windows.

use super::bubble_placement::BubblePlace;
use crate::features::zoom::domain::visible_area::ZoomView;

/// Un rectangle du bureau, en pixels physiques (coin haut gauche et taille).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WindowRect {
    fn center(self) -> (i64, i64) {
        (
            i64::from(self.x) + i64::from(self.width) / 2,
            i64::from(self.y) + i64::from(self.height) / 2,
        )
    }
}

/// La loupe grossit-elle ce rectangle ? Il faut un grossissement réel, et que le rectangle soit sur
/// l'écran que la loupe grossit (celui du curseur) : sur un autre écran, rien ne change pour lui.
fn is_magnified(rect: WindowRect, view: &ZoomView) -> bool {
    let (center_x, center_y) = rect.center();
    let screen = view.screen;
    view.frame.level > 1.0
        && (i64::from(screen.left)..i64::from(screen.right)).contains(&center_x)
        && (i64::from(screen.top)..i64::from(screen.bottom)).contains(&center_y)
}

/// Le rectangle de fenêtre qui, une fois grossi par la loupe, retombe sur `rect`.
///
/// La loupe montre la zone de l'écran qui commence en (`offset_x`, `offset_y`), en pixels du bureau, et la
/// grossit de `level` à partir du coin de l'écran : un point du bureau `p` s'affiche en
/// `screen.left + (p - offset_x) * level`. L'inverse donne `p = offset_x + (x - screen.left) / level`
/// (sur l'écran principal, `screen.left` vaut 0 : `offset_x + x / level`) ; la taille est divisée par
/// `level`. Arrondi au pixel, taille d'au moins 1. Sans zoom, avec un grossissement de 1 ou hors de
/// l'écran grossi, le rectangle est rendu tel quel.
pub fn compensated(rect: WindowRect, view: Option<ZoomView>) -> WindowRect {
    let Some(view) = view.filter(|view| is_magnified(rect, view)) else {
        return rect;
    };
    let level = f64::from(view.frame.level);
    let origin = |offset: i32, start: i32, at: i32| {
        (f64::from(offset) + f64::from(at - start) / level).round() as i32
    };
    let length = |length: u32| ((f64::from(length) / level).round() as u32).max(1);
    WindowRect {
        x: origin(view.frame.offset_x, view.screen.left, rect.x),
        y: origin(view.frame.offset_y, view.screen.top, rect.y),
        width: length(rect.width),
        height: length(rect.height),
    }
}

/// La même règle pour la fenêtre de la bulle, qui entoure la bulle d'une marge d'ombre de `margin` pixels :
/// la bulle est réduite et placée comme ci-dessus, et la marge, qui sert l'ombre et le liseré dessinés par la
/// page, reste entière autour d'elle (la page n'a donc rien à changer ; l'ombre est grossie avec le reste).
pub fn compensated_window(rect: WindowRect, margin: i32, view: Option<ZoomView>) -> WindowRect {
    let shrink = |length: u32| length.saturating_sub(2 * margin.unsigned_abs());
    let bubble = compensated(
        WindowRect {
            x: rect.x + margin,
            y: rect.y + margin,
            width: shrink(rect.width),
            height: shrink(rect.height),
        },
        view,
    );
    WindowRect {
        x: bubble.x - margin,
        y: bubble.y - margin,
        width: bubble.width + 2 * margin.unsigned_abs(),
        height: bubble.height + 2 * margin.unsigned_abs(),
    }
}

/// La même règle pour la place de la bulle seule (coin haut gauche, hauteur) et sa largeur : ce que la capture
/// voit du bureau pendant le zoom, avant que l'enregistrement recadre et grossisse.
pub fn compensated_place(
    place: BubblePlace,
    width: u32,
    view: Option<ZoomView>,
) -> (BubblePlace, u32) {
    let rect = compensated(
        WindowRect {
            x: place.x,
            y: place.y,
            width,
            height: place.diameter,
        },
        view,
    );
    let place = BubblePlace {
        x: rect.x,
        y: rect.y,
        diameter: rect.height,
    };
    (place, rect.width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::zoom::domain::live_zoom::{ScreenRect, ZoomFrame};

    const NORMAL: WindowRect = WindowRect {
        x: 1500,
        y: 800,
        width: 300,
        height: 300,
    };

    fn view(level: f32, offset: (i32, i32), screen: ScreenRect) -> Option<ZoomView> {
        Some(ZoomView {
            frame: ZoomFrame {
                level,
                offset_x: offset.0,
                offset_y: offset.1,
            },
            screen,
        })
    }

    const MAIN: ScreenRect = ScreenRect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn a_zoomed_view_shrinks_the_window_so_that_the_magnifier_gives_back_the_normal_rect() {
        let rect = compensated(NORMAL, view(2.0, (480, 270), MAIN));
        assert_eq!(
            rect,
            WindowRect {
                x: 1230,
                y: 670,
                width: 150,
                height: 150
            }
        );
        // Contrôle inverse : la loupe affiche `(p - offset) * level`.
        assert_eq!((rect.x - 480) * 2, NORMAL.x);
        assert_eq!((rect.y - 270) * 2, NORMAL.y);
    }

    #[test]
    fn a_zoom_of_one_or_no_zoom_leaves_the_rect_unchanged() {
        assert_eq!(compensated(NORMAL, view(1.0, (0, 0), MAIN)), NORMAL);
        assert_eq!(compensated(NORMAL, None), NORMAL);
    }

    #[test]
    fn a_bubble_on_another_screen_than_the_magnified_one_is_left_alone() {
        let other_screen = ScreenRect {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        assert_eq!(
            compensated(NORMAL, view(2.0, (2880, 540), other_screen)),
            NORMAL
        );
    }

    #[test]
    fn a_magnified_screen_away_from_the_origin_counts_from_its_own_corner() {
        let right_screen = ScreenRect {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        let on_right = WindowRect {
            x: 3400,
            y: 800,
            width: 200,
            height: 200,
        };
        let rect = compensated(on_right, view(2.0, (2400, 270), right_screen));
        assert_eq!((rect.x, rect.y, rect.width), (2400 + 740, 670, 100));
    }

    #[test]
    fn the_shadow_margin_stays_whole_around_the_shrunk_bubble() {
        // Bulle de 300 px en (1500, 800), marge d'ombre de 20 : fenêtre de 340 px en (1480, 780).
        let window = WindowRect {
            x: 1480,
            y: 780,
            width: 340,
            height: 340,
        };
        let zoomed = compensated_window(window, 20, view(2.0, (480, 270), MAIN));
        assert_eq!(
            zoomed,
            WindowRect {
                x: 1210,
                y: 650,
                width: 190,
                height: 190
            }
        );
        assert_eq!(
            compensated_window(window, 20, view(1.0, (0, 0), MAIN)),
            window
        );
        assert_eq!(compensated_window(window, 20, None), window);
    }

    #[test]
    fn the_size_never_falls_below_one_pixel() {
        let tiny = WindowRect {
            x: 10,
            y: 10,
            width: 1,
            height: 1,
        };
        let rect = compensated(tiny, view(4.0, (0, 0), MAIN));
        assert_eq!((rect.width, rect.height), (1, 1));
    }

    #[test]
    fn the_place_of_the_bubble_follows_the_same_rule() {
        let place = BubblePlace {
            x: 1500,
            y: 800,
            diameter: 300,
        };
        let (zoomed, width) = compensated_place(place, 300, view(2.0, (480, 270), MAIN));
        assert_eq!(
            (zoomed.x, zoomed.y, zoomed.diameter, width),
            (1230, 670, 150, 150)
        );
        assert_eq!(compensated_place(place, 300, None), (place, 300));
    }
}
