// La trace de la bulle caméra pendant un enregistrement : où elle était dans l'image de la vidéo, à
// chaque instant de la vidéo. Elle sert à la version sous-titrée, dont les répliques évitent la bulle
// là où elle était. Valeurs pures, sans fenêtre ni fichier.
//
// Deux repères à ne pas mélanger : la bulle est une fenêtre du bureau (pixels physiques, l'écran
// enregistré n'est pas forcément en (0, 0)), la vidéo est l'image de l'écran réduite à 1080 px de haut,
// éventuellement recadrée par le zoom en direct. `to_image` fait le passage de l'un à l'autre.

use super::bubble_placement::BubblePlace;

/// Un rectangle de l'image de la vidéo, en pixels, origine en haut à gauche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// La partie du bureau que montre l'image de la vidéo (pixels du bureau) : tout l'écran enregistré,
/// ou la zone que le zoom en direct laisse voir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesktopView {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

/// Où tombe la bulle dans une image de `image` = (largeur, hauteur) qui montre `view`. `None` si la
/// bulle est absente ou entièrement hors de l'image (autre écran, hors de la zone zoomée) ; une
/// bulle à moitié sortie est rognée aux bords de l'image.
pub fn to_image(
    bubble: Option<BubblePlace>,
    view: DesktopView,
    image: (u32, u32),
) -> Option<ImageRect> {
    let width = bubble.map(|place| place.diameter);
    to_image_wide(bubble, width?, view, image)
}

/// Comme `to_image`, pour une bulle large de `width` pixels du bureau (le rectangle est plus large que haut).
pub fn to_image_wide(
    bubble: Option<BubblePlace>,
    width: u32,
    view: DesktopView,
    image: (u32, u32),
) -> Option<ImageRect> {
    let bubble = bubble?;
    if view.width == 0 || view.height == 0 {
        return None;
    }
    let from_left = i64::from(bubble.x) - i64::from(view.left);
    let from_top = i64::from(bubble.y) - i64::from(view.top);
    let (left, right) = axis_span(from_left, i64::from(width), view.width, image.0);
    let (top, bottom) = axis_span(from_top, i64::from(bubble.diameter), view.height, image.1);
    let (left, right) = (left.max(0), right.min(i64::from(image.0)));
    let (top, bottom) = (top.max(0), bottom.min(i64::from(image.1)));
    if right <= left || bottom <= top {
        return None;
    }
    Some(ImageRect {
        x: left as u32,
        y: top as u32,
        width: (right - left) as u32,
        height: (bottom - top) as u32,
    })
}

/// Un axe ramené à l'image : où commence la bulle et où elle finit, en pixels de l'image (`pixels` de
/// côté). `offset` est le décalage depuis le bord de la vue, `side` la taille de la bulle (pixels du bureau).
fn axis_span(offset: i64, side: i64, shown: u32, pixels: u32) -> (i64, i64) {
    let scale = |desktop: i64| desktop * i64::from(pixels) / i64::from(shown);
    let start = scale(offset);
    (start, start + scale(side))
}

/// Les changements de place de la bulle, datés en millisecondes de la vidéo (pauses retirées).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BubbleTrace {
    changes: Vec<(i64, Option<ImageRect>)>,
}

impl BubbleTrace {
    /// Note la place de la bulle à cet instant. Sans changement depuis la dernière note, rien n'est
    /// gardé : la trace reste courte, même pour une longue vidéo.
    pub fn note(&mut self, millisecond: i64, rect: Option<ImageRect>) {
        if self.changes.last().is_some_and(|(_, last)| *last == rect) {
            return;
        }
        self.changes.push((millisecond, rect));
    }

    /// La place de la bulle à cet instant : la dernière notée au plus tard à cet instant ; `None`
    /// avant la première note (bulle absente).
    pub fn at(&self, millisecond: i64) -> Option<ImageRect> {
        let known = self
            .changes
            .partition_point(|(noted, _)| *noted <= millisecond);
        known.checked_sub(1).and_then(|index| self.changes[index].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: DesktopView = DesktopView {
        left: 1920,
        top: 0,
        width: 2880,
        height: 1800,
    };

    fn place(x: i32, y: i32, diameter: u32) -> Option<BubblePlace> {
        Some(BubblePlace { x, y, diameter })
    }

    #[test]
    fn bubble_is_moved_to_the_origin_of_the_screen_and_scaled_to_the_video() {
        // Écran 2880 × 1800 à droite d'un autre écran, vidéo 1728 × 1080 (réduite à 60 %).
        let rect = to_image(place(1920 + 2400, 1200, 300), SCREEN, (1728, 1080));

        assert_eq!(
            rect,
            Some(ImageRect {
                x: 1440,
                y: 720,
                width: 180,
                height: 180
            })
        );
    }

    #[test]
    fn a_wide_bubble_covers_more_of_the_image_than_it_is_high() {
        // Rectangle de 300 px de haut, 533 de large, sur le même écran réduit à 60 %.
        let rect = to_image_wide(place(1920 + 2000, 1200, 300), 533, SCREEN, (1728, 1080));

        assert_eq!(rect.map(|rect| (rect.width, rect.height)), Some((319, 180)));
    }

    #[test]
    fn bubble_on_another_screen_or_absent_is_ignored() {
        assert_eq!(to_image(place(100, 100, 200), SCREEN, (1728, 1080)), None);
        assert_eq!(to_image(None, SCREEN, (1728, 1080)), None);
    }

    #[test]
    fn bubble_half_out_of_the_screen_is_cut_at_the_edge() {
        let rect = to_image(place(1920 + 2780, 0, 200), SCREEN, (2880, 1800));

        assert_eq!(rect.map(|rect| (rect.x, rect.width)), Some((2780, 100)));
    }

    #[test]
    fn trace_gives_the_place_at_each_instant_and_keeps_only_changes() {
        let right = ImageRect {
            x: 1500,
            y: 800,
            width: 200,
            height: 200,
        };
        let left = ImageRect { x: 50, ..right };
        let mut trace = BubbleTrace::default();

        trace.note(0, Some(right));
        trace.note(500, Some(right));
        trace.note(60_000, Some(left));
        trace.note(90_000, None);

        assert_eq!(trace.changes.len(), 3);
        assert_eq!(trace.at(59_999), Some(right));
        assert_eq!(trace.at(60_000), Some(left));
        assert_eq!(trace.at(90_001), None);
        assert_eq!(BubbleTrace::default().at(10), None);
    }
}
