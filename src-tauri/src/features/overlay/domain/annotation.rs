// Annotations : les traits que le créateur dessine à l'écran, maintenu sur Ctrl + Maj + D
// (`docs/design.md` § 9 : rouge corail bordé d'un liseré sombre). Pur calcul, sans Windows : liste
// de traits, regroupement des points trop proches, écran d'origine, tout effacer.
// Les traits vivent en mémoire seulement ; chacun reste sur l'écran où il a commencé.

use super::ring::Color;

/// `--rouge-500` : le trait des annotations.
const STROKE_COLOR: Color = Color {
    red: 0xe9,
    green: 0x50,
    blue: 0x4d,
};
/// `--graphite-950` : le liseré sombre qui garde le trait lisible sur fond clair.
const OUTLINE_COLOR: Color = Color {
    red: 0x09,
    green: 0x09,
    blue: 0x0b,
};
/// Épaisseur du trait et largeur du liseré, en pixels à 100 % d'échelle.
const THICKNESS: f32 = 4.0;
const OUTLINE_WIDTH: f32 = 2.0;
/// Distance minimale entre deux points gardés, en pixels : en deçà, le point est regroupé avec le
/// précédent (une minute de dessin ne produit pas des milliers de points inutiles).
const MIN_POINT_DISTANCE: i32 = 3;
/// Un trait n'est dessiné qu'à partir de ce nombre de points : un simple clic ne dessine rien.
const MIN_DRAWABLE_POINTS: usize = 2;

/// Un écran, en pixels du bureau virtuel (coin haut gauche inclus, coin bas droit exclu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Un point du bureau virtuel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrokePoint {
    pub x: i32,
    pub y: i32,
}

impl StrokePoint {
    fn is_far_from(self, other: Self) -> bool {
        let (dx, dy) = (self.x - other.x, self.y - other.y);
        dx * dx + dy * dy >= MIN_POINT_DISTANCE * MIN_POINT_DISTANCE
    }
}

/// Allure d'un trait sur un écran donné (épaisseurs déjà mises à l'échelle de cet écran).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeLook {
    pub thickness: f32,
    pub outline_width: f32,
    pub color: Color,
    pub outline_color: Color,
}

impl StrokeLook {
    /// Allure du trait sur un écran dont l'échelle est `factor` (1,5 pour 150 %).
    pub fn scaled(factor: f32) -> Self {
        Self {
            thickness: THICKNESS * factor,
            outline_width: OUTLINE_WIDTH * factor,
            color: STROKE_COLOR,
            outline_color: OUTLINE_COLOR,
        }
    }
}

/// Un trait : les points suivis par la souris, et l'écran où il a commencé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    screen: ScreenArea,
    points: Vec<StrokePoint>,
}

impl Stroke {
    pub fn screen(&self) -> ScreenArea {
        self.screen
    }

    pub fn points(&self) -> &[StrokePoint] {
        &self.points
    }

    fn is_drawable(&self) -> bool {
        self.points.len() >= MIN_DRAWABLE_POINTS
    }
}

/// Les traits de l'écran, du plus ancien au plus récent. Le dernier est « en cours » tant que le
/// créateur n'a pas relâché le bouton de la souris.
#[derive(Debug, Default)]
pub struct Annotations {
    strokes: Vec<Stroke>,
    is_stroke_open: bool,
}

impl Annotations {
    /// Commence un trait à `point`, sur `screen`. Un trait resté ouvert est d'abord fermé.
    pub fn begin_stroke(&mut self, screen: ScreenArea, point: StrokePoint) {
        self.end_stroke();
        self.strokes.push(Stroke {
            screen,
            points: vec![point],
        });
        self.is_stroke_open = true;
    }

    /// Ajoute `point` au trait en cours. Renvoie `true` si le dessin change : sans trait en cours,
    /// ou si le point est trop proche du précédent, il est ignoré.
    pub fn extend_stroke(&mut self, point: StrokePoint) -> bool {
        if !self.is_stroke_open {
            return false;
        }
        let Some(stroke) = self.strokes.last_mut() else {
            return false;
        };
        if stroke
            .points
            .last()
            .is_some_and(|last| !point.is_far_from(*last))
        {
            return false;
        }
        stroke.points.push(point);
        true
    }

    /// Ferme le trait en cours. Un trait d'un seul point (simple clic) n'est pas gardé.
    /// Renvoie `true` si un trait vient d'être retiré.
    pub fn end_stroke(&mut self) -> bool {
        if !self.is_stroke_open {
            return false;
        }
        self.is_stroke_open = false;
        let is_dot = self
            .strokes
            .last()
            .is_some_and(|stroke| !stroke.is_drawable());
        if is_dot {
            self.strokes.pop();
        }
        is_dot
    }

    /// L'écran du trait en cours, s'il y en a un.
    pub fn open_screen(&self) -> Option<ScreenArea> {
        self.strokes
            .last()
            .filter(|_| self.is_stroke_open)
            .map(Stroke::screen)
    }

    /// Retire les traits dont l'écran n'est plus branché (`screens` = écrans actuels). Renvoie
    /// `true` si au moins un trait est retiré.
    pub fn remove_off_screens(&mut self, screens: &[ScreenArea]) -> bool {
        if self
            .open_screen()
            .is_some_and(|screen| !screens.contains(&screen))
        {
            self.is_stroke_open = false;
        }
        let before = self.strokes.len();
        self.strokes
            .retain(|stroke| screens.contains(&stroke.screen));
        self.strokes.len() != before
    }

    /// Efface tous les traits.
    pub fn clear(&mut self) {
        self.strokes.clear();
        self.is_stroke_open = false;
    }

    /// Au moins un trait est à dessiner (le trait en cours compte dès son 2e point).
    pub fn has_strokes(&self) -> bool {
        self.strokes.iter().any(Stroke::is_drawable)
    }

    /// Les traits à dessiner sur `screen`.
    pub fn drawable_on(&self, screen: ScreenArea) -> impl Iterator<Item = &Stroke> {
        self.strokes
            .iter()
            .filter(move |stroke| stroke.is_drawable() && stroke.screen == screen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: ScreenArea = ScreenArea {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    const SECOND_SCREEN: ScreenArea = ScreenArea {
        left: 1920,
        top: 0,
        right: 3840,
        bottom: 1080,
    };

    fn at(x: i32, y: i32) -> StrokePoint {
        StrokePoint { x, y }
    }

    #[test]
    fn a_single_click_draws_nothing() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(10, 10));
        assert!(!annotations.has_strokes());
        assert!(annotations.end_stroke());
        assert_eq!(annotations.drawable_on(SCREEN).count(), 0);
    }

    #[test]
    fn a_stroke_is_drawn_from_its_second_point() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(10, 10));
        assert!(annotations.extend_stroke(at(20, 10)));
        assert!(annotations.has_strokes());
        assert!(!annotations.end_stroke());
        assert_eq!(annotations.drawable_on(SCREEN).count(), 1);
    }

    #[test]
    fn points_too_close_to_the_previous_one_are_merged() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(10, 10));
        assert!(!annotations.extend_stroke(at(11, 11)));
        assert!(!annotations.extend_stroke(at(12, 10)));
        assert!(annotations.extend_stroke(at(13, 10)));
        let points = annotations.drawable_on(SCREEN).next().unwrap().points();
        assert_eq!(points, [at(10, 10), at(13, 10)]);
    }

    #[test]
    fn points_without_an_open_stroke_are_ignored() {
        let mut annotations = Annotations::default();
        assert!(!annotations.extend_stroke(at(50, 50)));
        annotations.begin_stroke(SCREEN, at(10, 10));
        annotations.extend_stroke(at(30, 10));
        annotations.end_stroke();
        assert!(!annotations.extend_stroke(at(60, 10)));
        assert_eq!(
            annotations
                .drawable_on(SCREEN)
                .next()
                .unwrap()
                .points()
                .len(),
            2
        );
    }

    #[test]
    fn a_stroke_stays_on_the_screen_where_it_started() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(1900, 500));
        annotations.extend_stroke(at(2000, 500));
        assert_eq!(annotations.drawable_on(SCREEN).count(), 1);
        assert_eq!(annotations.drawable_on(SECOND_SCREEN).count(), 0);
    }

    #[test]
    fn a_new_stroke_closes_the_previous_one() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(10, 10));
        annotations.extend_stroke(at(30, 10));
        annotations.begin_stroke(SCREEN, at(100, 100));
        annotations.extend_stroke(at(130, 100));
        assert_eq!(annotations.drawable_on(SCREEN).count(), 2);
    }

    #[test]
    fn clear_removes_every_stroke() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(10, 10));
        annotations.extend_stroke(at(30, 10));
        annotations.clear();
        assert!(!annotations.has_strokes());
        assert!(!annotations.extend_stroke(at(60, 10)));
    }

    #[test]
    fn strokes_of_unplugged_screens_are_removed() {
        let mut annotations = Annotations::default();
        annotations.begin_stroke(SCREEN, at(10, 10));
        annotations.extend_stroke(at(30, 10));
        annotations.end_stroke();
        annotations.begin_stroke(SECOND_SCREEN, at(2000, 10));
        annotations.extend_stroke(at(2030, 10));
        assert_eq!(annotations.open_screen(), Some(SECOND_SCREEN));
        assert!(annotations.remove_off_screens(&[SCREEN]));
        assert_eq!(annotations.drawable_on(SCREEN).count(), 1);
        assert_eq!(annotations.open_screen(), None);
        assert!(!annotations.extend_stroke(at(2060, 10)));
        assert!(!annotations.remove_off_screens(&[SCREEN]));
    }

    #[test]
    fn the_look_scales_with_the_screen() {
        let look = StrokeLook::scaled(1.5);
        assert_eq!(look.thickness, 6.0);
        assert_eq!(look.outline_width, 3.0);
    }
}
