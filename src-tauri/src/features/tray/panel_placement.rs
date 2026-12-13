// Où poser le panneau de l'icône : au-dessus de l'icône, centré sur elle, toujours entièrement dans
// la zone de travail de l'écran (hors barre des tâches). Calcul pur, en pixels physiques : il se
// teste sans Windows ni écran, pour une icône au bord droit, dans le menu de débordement (^) ou sur
// un écran à 150 %.

/// Un rectangle en pixels physiques du bureau (le haut et la gauche comptent, le bas et la droite
/// sont exclus), comme l'icône et la zone de travail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Espace laissé entre l'icône et le panneau, en pixels physiques.
const GAP: i32 = 8;

/// Garde-fous de la hauteur demandée par la page, en points. Le maximum dépasse largement le panneau
/// le plus long (environ 1 020) : c'est l'écran qui limite sa hauteur, et la page défile alors.
const MIN_HEIGHT: f64 = 200.0;
const MAX_HEIGHT: f64 = 1600.0;

/// La hauteur à donner au panneau pour celle que demande la page ; `None` si ce n'est pas un nombre fini.
pub fn panel_height(requested: f64) -> Option<f64> {
    requested
        .is_finite()
        .then(|| requested.clamp(MIN_HEIGHT, MAX_HEIGHT))
}

/// Coin haut gauche du panneau (de taille `width` × `height`) : au-dessus de l'icône, centré sur
/// elle. Si l'icône est sous une barre des tâches en haut de l'écran, il se pose dessous. Dans tous
/// les cas il reste dans `work` ; un panneau plus grand que la zone se cale en haut à gauche.
pub fn panel_position(icon: PixelRect, width: i32, height: i32, work: PixelRect) -> (i32, i32) {
    let centered_x = (icon.left + icon.right) / 2 - width / 2;
    let above_y = icon.top - GAP - height;
    let y = if above_y >= work.top {
        above_y
    } else {
        icon.bottom + GAP
    };
    (
        clamp_inside(centered_x, width, work.left, work.right),
        clamp_inside(y, height, work.top, work.bottom),
    )
}

/// Ramène `start` pour que `start..start + length` tienne dans `min..max` ; le bord de départ prime
/// si la zone est trop petite.
fn clamp_inside(start: i32, length: i32, min: i32, max: i32) -> i32 {
    start.min(max - length).max(min)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Écran 1920 × 1080, barre des tâches de 48 px en bas : zone de travail jusqu'à y = 1032.
    const WORK: PixelRect = PixelRect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1032,
    };

    fn icon_at(left: i32, top: i32, size: i32) -> PixelRect {
        PixelRect {
            left,
            top,
            right: left + size,
            bottom: top + size,
        }
    }

    #[test]
    fn the_longest_panel_keeps_its_full_height() {
        // Enregistrement en cours et micro choisi débranché : « Quitter » est tout en bas.
        assert_eq!(panel_height(1019.0), Some(1019.0));
    }

    #[test]
    fn an_absurd_height_is_bounded_or_refused() {
        assert_eq!(panel_height(0.0), Some(MIN_HEIGHT));
        assert_eq!(panel_height(1e9), Some(MAX_HEIGHT));
        assert_eq!(panel_height(f64::NAN), None);
    }

    #[test]
    fn panel_sits_above_the_icon_and_centered() {
        let icon = icon_at(1000, 1040, 24);
        assert_eq!(panel_position(icon, 320, 400, WORK), (852, 632));
    }

    #[test]
    fn panel_stays_inside_the_work_area_for_an_icon_at_the_right_edge() {
        let icon = icon_at(1890, 1040, 24);
        let (x, y) = panel_position(icon, 320, 400, WORK);
        assert_eq!((x, y), (1600, 632));
        assert!(x + 320 <= WORK.right);
    }

    #[test]
    fn panel_opens_above_the_overflow_menu() {
        // L'icône est dans le menu de débordement : au-dessus de la barre, déjà dans la zone de travail.
        let icon = icon_at(1850, 900, 24);
        let (x, y) = panel_position(icon, 320, 400, WORK);
        assert_eq!((x, y), (1600, 492));
        assert!(y + 400 <= icon.top);
    }

    #[test]
    fn panel_scaled_to_150_percent_stays_whole_and_sharp() {
        // 150 % : le panneau de 320 × 400 points fait 480 × 600 pixels, l'icône 36.
        let work = PixelRect {
            left: 0,
            top: 0,
            right: 2880,
            bottom: 1548,
        };
        let icon = icon_at(2830, 1560, 36);
        let (x, y) = panel_position(icon, 480, 600, work);
        // Au-dessus de l'icône ferait déborder de 4 px sur la barre des tâches : il remonte d'autant.
        assert_eq!((x, y), (2400, 948));
        assert!(y + 600 <= work.bottom && x + 480 <= work.right);
    }

    #[test]
    fn panel_goes_below_the_icon_when_the_taskbar_is_at_the_top() {
        let work = PixelRect {
            top: 48,
            bottom: 1080,
            ..WORK
        };
        let icon = icon_at(1000, 12, 24);
        assert_eq!(panel_position(icon, 320, 400, work), (852, 48));
    }

    #[test]
    fn panel_on_a_secondary_screen_stays_on_that_screen() {
        let work = PixelRect {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1032,
        };
        let icon = icon_at(-20, 1040, 24);
        let (x, y) = panel_position(icon, 320, 400, work);
        assert!(x >= work.left && x + 320 <= work.right);
        assert_eq!(y, 632);
    }
}
