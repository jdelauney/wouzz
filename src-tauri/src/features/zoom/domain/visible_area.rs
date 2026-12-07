// Ce que le zoom en direct montre à un instant, vu de l'enregistrement : la zone du bureau grossie
// (publiée par le fil du grossissement) devient une zone de pixels dans l'image capturée de l'écran
// enregistré. Sans Windows.

use super::live_zoom::{ScreenRect, ZoomFrame};

/// Grossissement affiché à un instant, et l'écran qui le porte (celui du curseur à cet instant).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomView {
    pub frame: ZoomFrame,
    pub screen: ScreenRect,
}

/// Zone rectangulaire d'une image, en pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl PixelRect {
    /// L'image entière : aucun recadrage.
    pub fn full(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }
}

/// Zone de l'image capturée que le zoom laisse voir. `recorded` est l'écran enregistré (pixels du
/// bureau), `image` la taille de l'image capturée. Sans zoom, ou si le zoom est sur un autre écran
/// que celui qu'on enregistre, c'est l'image entière : la vidéo reste identique.
pub fn visible_region(
    view: Option<ZoomView>,
    recorded: ScreenRect,
    image: (u32, u32),
) -> PixelRect {
    let full = PixelRect::full(image.0, image.1);
    let Some(view) = view else {
        return full;
    };
    let screen_width = i64::from(recorded.right) - i64::from(recorded.left);
    let screen_height = i64::from(recorded.bottom) - i64::from(recorded.top);
    let level = f64::from(view.frame.level);
    if view.screen != recorded || level <= 1.0 || screen_width <= 0 || screen_height <= 0 {
        return full;
    }
    let (width, x) = axis(
        image.0,
        screen_width,
        i64::from(view.frame.offset_x) - i64::from(recorded.left),
        level,
    );
    let (height, y) = axis(
        image.1,
        screen_height,
        i64::from(view.frame.offset_y) - i64::from(recorded.top),
        level,
    );
    PixelRect {
        x,
        y,
        width,
        height,
    }
}

/// Longueur et début de la zone visible sur un axe : la longueur de l'image divisée par le
/// grossissement, à la place donnée par le décalage (en pixels du bureau, depuis le bord de l'écran),
/// sans jamais sortir de l'image.
fn axis(image_len: u32, screen_len: i64, offset: i64, level: f64) -> (u32, u32) {
    let scale = f64::from(image_len) / screen_len as f64;
    let len = (f64::from(image_len) / level)
        .round()
        .clamp(1.0, f64::from(image_len)) as u32;
    let start = (offset as f64 * scale)
        .round()
        .clamp(0.0, f64::from(image_len - len)) as u32;
    (len, start)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: ScreenRect = ScreenRect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    fn view(level: f32, offset_x: i32, offset_y: i32, screen: ScreenRect) -> Option<ZoomView> {
        Some(ZoomView {
            frame: ZoomFrame {
                level,
                offset_x,
                offset_y,
            },
            screen,
        })
    }

    #[test]
    fn without_zoom_the_whole_image_is_kept() {
        assert_eq!(
            visible_region(None, SCREEN, (1920, 1080)),
            PixelRect::full(1920, 1080)
        );
    }

    #[test]
    fn a_level_of_one_keeps_the_whole_image() {
        let region = visible_region(view(1.0, 0, 0, SCREEN), SCREEN, (1920, 1080));
        assert_eq!(region, PixelRect::full(1920, 1080));
    }

    #[test]
    fn twice_the_zoom_keeps_the_half_around_the_offset() {
        let region = visible_region(view(2.0, 480, 270, SCREEN), SCREEN, (1920, 1080));
        assert_eq!(
            region,
            PixelRect {
                x: 480,
                y: 270,
                width: 960,
                height: 540
            }
        );
    }

    #[test]
    fn the_region_scales_with_an_image_of_another_size_than_the_desktop() {
        // Image de 3840 × 2160 pour un écran compté 1920 × 1080 (ne devrait pas arriver, mais le
        // rapport reste juste).
        let region = visible_region(view(2.0, 480, 270, SCREEN), SCREEN, (3840, 2160));
        assert_eq!(
            region,
            PixelRect {
                x: 960,
                y: 540,
                width: 1920,
                height: 1080
            }
        );
    }

    #[test]
    fn an_offset_is_taken_from_the_recorded_screen_origin() {
        let right = ScreenRect {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        let region = visible_region(view(2.0, 2880, 540, right), right, (1920, 1080));
        assert_eq!(
            region,
            PixelRect {
                x: 960,
                y: 540,
                width: 960,
                height: 540
            }
        );
    }

    #[test]
    fn a_screen_left_of_the_origin_works_with_negative_coordinates() {
        let left = ScreenRect {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        let region = visible_region(view(4.0, -1920, 0, left), left, (1920, 1080));
        assert_eq!(
            region,
            PixelRect {
                x: 0,
                y: 0,
                width: 480,
                height: 270
            }
        );
    }

    #[test]
    fn a_zoom_on_another_screen_leaves_the_recorded_one_untouched() {
        let right = ScreenRect {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        let region = visible_region(view(2.0, 2880, 540, right), SCREEN, (1920, 1080));
        assert_eq!(region, PixelRect::full(1920, 1080));
    }

    #[test]
    fn the_region_never_leaves_the_image() {
        let region = visible_region(view(3.0, 5000, 5000, SCREEN), SCREEN, (1920, 1080));
        assert_eq!(
            (region.x + region.width, region.y + region.height),
            (1920, 1080)
        );
    }
}
