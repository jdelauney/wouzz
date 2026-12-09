// Annotations : les traits que le créateur dessine à l'écran, maintenu sur Ctrl + Maj + D
// (`docs/design.md` § 9 : rouge corail bordé d'un liseré sombre par défaut). Pur calcul, sans Windows :
// liste de traits, regroupement des points trop proches, écran d'origine, tout effacer.
// Un trait a une forme (US-030) : le tracé libre suit tous les points, les autres formes n'en gardent
// que deux (l'appui et la position courante) et la zone qu'ils délimitent.
// Les traits vivent en mémoire seulement ; chacun reste sur l'écran où il a commencé et garde la
// couleur et l'épaisseur réglées quand il a commencé (un réglage change le prochain trait seulement).

use std::time::Instant;

use super::annotation_shape::AnnotationShape;
use super::ring::Color;
use crate::features::settings::domain::appearance::AnnotationsAppearance;
/// `--graphite-950` : le liseré sombre qui garde le trait lisible sur fond clair.
const OUTLINE_COLOR: Color = Color {
    red: 0x09,
    green: 0x09,
    blue: 0x0b,
};
/// Largeur du liseré, en pixels à 100 % d'échelle.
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

/// Le crayon d'un trait : sa couleur et son épaisseur (pixels à 100 % d'échelle), réglées dans les Réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pen {
    pub color: Color,
    pub thickness: u16,
}

impl Pen {
    pub fn from_appearance(appearance: &AnnotationsAppearance) -> Self {
        let [red, green, blue] = appearance.color.rgb();
        Self {
            color: Color { red, green, blue },
            thickness: appearance.thickness,
        }
    }
}

impl Default for Pen {
    /// Le crayon du préréglage « Tutoriel » : rouge corail, 4 px.
    fn default() -> Self {
        Self::from_appearance(&AnnotationsAppearance::tutorial())
    }
}

/// Ce qui est commun à tous les traits d'un écran : le liseré sombre et l'échelle de l'écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeLook {
    pub outline_width: f32,
    pub outline_color: Color,
    scale: f32,
}

impl StrokeLook {
    /// Allure des traits sur un écran dont l'échelle est `factor` (1,5 pour 150 %).
    pub fn scaled(factor: f32) -> Self {
        Self {
            outline_width: OUTLINE_WIDTH * factor,
            outline_color: OUTLINE_COLOR,
            scale: factor,
        }
    }

    /// Épaisseur du trait fait avec ce crayon, mise à l'échelle de l'écran.
    pub fn thickness(&self, pen: &Pen) -> f32 {
        f32::from(pen.thickness) * self.scale
    }
}

/// Un trait : les points suivis par la souris, l'écran où il a commencé, son crayon et sa forme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    screen: ScreenArea,
    points: Vec<StrokePoint>,
    pen: Pen,
    shape: AnnotationShape,
    /// Quand le fondu commence (délai d'effacement écoulé) ; `None` : le trait reste jusqu'à Échap.
    expires_at: Option<Instant>,
}

impl Stroke {
    pub fn pen(&self) -> Pen {
        self.pen
    }

    pub fn screen(&self) -> ScreenArea {
        self.screen
    }

    pub fn shape(&self) -> AnnotationShape {
        self.shape
    }

    pub fn points(&self) -> &[StrokePoint] {
        &self.points
    }

    /// Libre : au moins 2 points. Autre forme : l'appui et un point à 3 px au moins de lui (un clic
    /// sans glisser, ou un glisser minuscule, ne dessine rien).
    fn is_drawable(&self) -> bool {
        match self.points.as_slice() {
            [first, second] if !self.shape.is_free() => second.is_far_from(*first),
            points => self.shape.is_free() && points.len() >= MIN_DRAWABLE_POINTS,
        }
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
    /// Commence un trait à `point`, sur `screen`, avec le crayon `pen` et la forme `shape`. Un trait
    /// resté ouvert est d'abord fermé.
    pub fn begin_stroke(
        &mut self,
        screen: ScreenArea,
        point: StrokePoint,
        pen: Pen,
        shape: AnnotationShape,
    ) {
        self.end_stroke();
        self.strokes.push(Stroke {
            screen,
            points: vec![point],
            pen,
            shape,
            expires_at: None,
        });
        self.is_stroke_open = true;
    }

    /// Ajoute `point` au trait en cours. Renvoie `true` si le dessin change : sans trait en cours,
    /// ou si le point est trop proche du précédent, il est ignoré. Une forme autre que libre garde
    /// l'appui et remplace sa position courante.
    pub fn extend_stroke(&mut self, point: StrokePoint) -> bool {
        if !self.is_stroke_open {
            return false;
        }
        let Some(stroke) = self.strokes.last_mut() else {
            return false;
        };
        if !stroke.shape.is_free() {
            let is_same = stroke.points.get(1) == Some(&point);
            stroke.points.truncate(1);
            stroke.points.push(point);
            return !is_same;
        }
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

// Effacement automatique (fondu) : un fichier à part, qui voit les champs privés des traits.
#[path = "annotation_fade.rs"]
pub mod fade;

#[cfg(test)]
#[path = "annotation_tests.rs"]
mod tests;
