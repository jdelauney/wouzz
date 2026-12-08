// La géométrie Direct2D d'un trait d'annotation selon sa forme (US-030) : ligne brisée pour le tracé
// libre, segment pour la ligne, segment et pointe pour la flèche, rectangle, rectangle arrondi ou
// ellipse inscrits dans la zone parcourue. Les calculs (zone, pointe, rayon) sont dans le domaine ;
// ici, seulement leur traduction en géométries. Les formes ne sont jamais remplies : on les contourne.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, D2D1_ROUNDED_RECT, ID2D1Factory, ID2D1Geometry, ID2D1GeometrySink,
};
use windows::core::{Interface, Result};

use crate::features::overlay::domain::annotation::{ScreenArea, Stroke, StrokePoint};
use crate::features::overlay::domain::annotation_shape::{AnnotationShape, PixelRect, arrow_head};

/// Géométrie du trait, en pixels de l'écran `area` ; `thickness` (déjà à l'échelle de l'écran)
/// règle la pointe de la flèche et les coins arrondis.
pub fn stroke_geometry(
    factory: &ID2D1Factory,
    stroke: &Stroke,
    area: ScreenArea,
    thickness: f32,
) -> Result<ID2D1Geometry> {
    let points: Vec<StrokePoint> = stroke
        .points()
        .iter()
        .map(|point| StrokePoint {
            x: point.x - area.left,
            y: point.y - area.top,
        })
        .collect();
    let shape = stroke.shape();
    match (shape, points.as_slice()) {
        (AnnotationShape::Free, _) | (_, [] | [_]) => path(factory, |sink| polyline(sink, &points)),
        (AnnotationShape::Line, [from, to]) => path(factory, |sink| polyline(sink, &[*from, *to])),
        (AnnotationShape::Arrow, [from, to]) => {
            path(factory, |sink| arrow(sink, *from, *to, thickness))
        }
        (_, [from, to]) => {
            closed_shape(factory, shape, PixelRect::inscribed(*from, *to), thickness)
        }
        _ => path(factory, |sink| polyline(sink, &points)),
    }
}

/// Rectangle, rectangle arrondi ou ellipse dans `rect`.
fn closed_shape(
    factory: &ID2D1Factory,
    shape: AnnotationShape,
    rect: PixelRect,
    thickness: f32,
) -> Result<ID2D1Geometry> {
    match shape {
        AnnotationShape::Ellipse => ellipse_geometry(factory, rect),
        AnnotationShape::RoundedRectangle => rounded_rectangle_geometry(factory, rect, thickness),
        _ => rectangle_geometry(factory, rect),
    }
}

/// Le rectangle `rect` aux coins vifs.
fn rectangle_geometry(factory: &ID2D1Factory, rect: PixelRect) -> Result<ID2D1Geometry> {
    let area = bounds(rect);
    // SAFETY : la structure vit jusqu'au retour de l'appel, qui en copie le contenu.
    unsafe { factory.CreateRectangleGeometry(&area)?.cast() }
}

/// L'ellipse inscrite dans `rect`.
fn ellipse_geometry(factory: &ID2D1Factory, rect: PixelRect) -> Result<ID2D1Geometry> {
    let ellipse = D2D1_ELLIPSE {
        point: Vector2 {
            x: (rect.left + rect.right) / 2.0,
            y: (rect.top + rect.bottom) / 2.0,
        },
        radiusX: rect.width() / 2.0,
        radiusY: rect.height() / 2.0,
    };
    // SAFETY : la structure vit jusqu'au retour de l'appel, qui en copie le contenu.
    unsafe { factory.CreateEllipseGeometry(&ellipse)?.cast() }
}

/// Le rectangle `rect` aux coins arrondis, dont le rayon suit l'épaisseur du trait.
fn rounded_rectangle_geometry(
    factory: &ID2D1Factory,
    rect: PixelRect,
    thickness: f32,
) -> Result<ID2D1Geometry> {
    let radius = rect.corner_radius(thickness);
    let rounded = D2D1_ROUNDED_RECT {
        rect: bounds(rect),
        radiusX: radius,
        radiusY: radius,
    };
    // SAFETY : la structure vit jusqu'au retour de l'appel, qui en copie le contenu.
    unsafe { factory.CreateRoundedRectangleGeometry(&rounded)?.cast() }
}

/// La zone `rect` au format Direct2D.
fn bounds(rect: PixelRect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

/// Construit un chemin : `draw` ajoute ses figures au récepteur, qui est fermé ensuite.
fn path(factory: &ID2D1Factory, draw: impl FnOnce(&ID2D1GeometrySink)) -> Result<ID2D1Geometry> {
    // SAFETY : la géométrie et son récepteur sont créés ici, le récepteur est fermé avant le retour.
    unsafe {
        let geometry = factory.CreatePathGeometry()?;
        let sink = geometry.Open()?;
        draw(&sink);
        sink.Close()?;
        geometry.cast()
    }
}

fn vector(point: StrokePoint) -> Vector2 {
    Vector2 {
        x: point.x as f32,
        y: point.y as f32,
    }
}

/// Une figure ouverte qui suit les points (un seul point : un point, que le trait arrondi montre).
fn polyline(sink: &ID2D1GeometrySink, points: &[StrokePoint]) {
    let Some((first, rest)) = points.split_first() else {
        return;
    };
    let rest: Vec<Vector2> = rest.iter().map(|point| vector(*point)).collect();
    // SAFETY : le récepteur est ouvert ; les points vivent jusqu'au retour des appels.
    unsafe {
        sink.BeginFigure(vector(*first), D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLines(&rest);
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
    }
}

/// Le trait de `from` à `to`, puis la pointe : deux branches qui se rejoignent à l'arrivée.
fn arrow(sink: &ID2D1GeometrySink, from: StrokePoint, to: StrokePoint, thickness: f32) {
    polyline(sink, &[from, to]);
    let Some(head) = arrow_head(from, to, thickness) else {
        return;
    };
    let [left, right] = head.wings.map(|(x, y)| Vector2 { x, y });
    // SAFETY : le récepteur est ouvert ; les points vivent jusqu'au retour des appels.
    unsafe {
        sink.BeginFigure(left, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLines(&[vector(to), right]);
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
    }
}
