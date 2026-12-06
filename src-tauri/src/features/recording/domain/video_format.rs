// Format de la vidéo : 1080 px de haut, largeur proportionnelle à l'écran arrondie au pair
// (l'encodeur H.264 refuse les tailles impaires), 30 images par seconde.

/// Hauteur de toutes les vidéos.
pub const OUTPUT_HEIGHT: u32 = 1080;
/// Images par seconde.
pub const FRAME_RATE: u32 = 30;
/// Débit visé (bits par seconde) : net pour un écran de tutoriel à 1080p30.
pub const BITRATE: u32 = 10_000_000;

/// Taille de l'image de la vidéo, en pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoSize {
    pub width: u32,
    pub height: u32,
}

pub struct VideoFormat;

impl VideoFormat {
    /// Taille de la vidéo pour un écran de `screen_width` × `screen_height` pixels physiques :
    /// les proportions de l'écran sont gardées, à 1080 px de haut. Un écran de taille inconnue
    /// (zéro) donne du 16:9.
    pub fn output_size(screen_width: u32, screen_height: u32) -> VideoSize {
        if screen_width == 0 || screen_height == 0 {
            return VideoSize {
                width: 1920,
                height: OUTPUT_HEIGHT,
            };
        }
        let exact = (u64::from(screen_width) * u64::from(OUTPUT_HEIGHT)
            + u64::from(screen_height) / 2)
            / u64::from(screen_height);
        // Arrondi au pair le plus proche (un nombre impair monte d'une unité).
        let width = (exact.div_ceil(2) * 2) as u32;
        VideoSize {
            width,
            height: OUTPUT_HEIGHT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(screen_width: u32, screen_height: u32) -> (u32, u32) {
        let size = VideoFormat::output_size(screen_width, screen_height);
        (size.width, size.height)
    }

    #[test]
    fn full_hd_screen_keeps_its_size() {
        assert_eq!(size(1920, 1080), (1920, 1080));
    }

    #[test]
    fn scaled_screen_is_reduced_without_cropping() {
        // Écran 2880 × 1800 (échelle 150 %) : 16:10.
        assert_eq!(size(2880, 1800), (1728, 1080));
    }

    #[test]
    fn sixteen_ten_screen_keeps_its_proportions() {
        assert_eq!(size(1920, 1200), (1728, 1080));
    }

    #[test]
    fn ultra_wide_keeps_its_proportions() {
        assert_eq!(size(3440, 1440), (2580, 1080));
    }

    #[test]
    fn width_is_always_even() {
        assert_eq!(size(1366, 768), (1922, 1080));
        assert_eq!(size(1000, 999).0 % 2, 0);
    }

    #[test]
    fn unknown_screen_falls_back_to_16_9() {
        assert_eq!(size(0, 0), (1920, 1080));
    }
}
