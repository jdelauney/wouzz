// Le signe de la forme active, dessiné dans un coin de l'image du curseur crayon (US-030) : un
// petit pictogramme (zigzag, ligne, flèche, rectangle, rectangle arrondi, ellipse) calculé ici en
// segments puis rastérisé, sans ressource externe. Il vit dans le curseur, donc il suit la souris
// sans le moindre retard.

use crate::features::overlay::domain::annotation_shape::AnnotationShape;

type Point = (f32, f32);
type Segment = (Point, Point);

/// Coin haut gauche et côté de la zone du signe, en pixels de l'image du curseur : le coin bas droit,
/// libre de part et d'autre du crayon.
const BOX_ORIGIN: f32 = 20.0;
const BOX_SIDE: f32 = 9.0;
/// Demi-épaisseur du trait du signe, et épaisseur du liseré sombre autour.
const HALF_STROKE: f32 = 0.9;
const OUTLINE: f32 = 1.0;
/// Nombre de côtés de l'ellipse (un polygone suffit à cette taille).
const ELLIPSE_SIDES: usize = 16;

/// Dessine le signe de `shape` dans `pixels` (carré de `size` pixels, BGRA) : trait de couleur `body`
/// bordé de `outline`.
pub fn paint_sign(
    pixels: &mut [u32],
    size: usize,
    shape: AnnotationShape,
    body: u32,
    outline: u32,
) {
    let segments = sign_segments(shape);
    for y in 0..size {
        for x in 0..size {
            let center = (x as f32 + 0.5, y as f32 + 0.5);
            let distance = segments
                .iter()
                .map(|segment| distance_to_segment(center, *segment))
                .fold(f32::MAX, f32::min);
            if distance <= HALF_STROKE {
                pixels[y * size + x] = body;
            } else if distance <= HALF_STROKE + OUTLINE {
                pixels[y * size + x] = outline;
            }
        }
    }
}

/// Les segments du signe, déjà placés dans l'image du curseur.
fn sign_segments(shape: AnnotationShape) -> Vec<Segment> {
    let place = |(x, y): Point| (BOX_ORIGIN + x * BOX_SIDE, BOX_ORIGIN + y * BOX_SIDE);
    unit_segments(shape)
        .into_iter()
        .map(|(from, to)| (place(from), place(to)))
        .collect()
}

/// Les segments du signe dans un carré de côté 1.
fn unit_segments(shape: AnnotationShape) -> Vec<Segment> {
    match shape {
        AnnotationShape::Free => polyline(&[(0.0, 0.8), (0.3, 0.2), (0.6, 0.8), (1.0, 0.1)]),
        AnnotationShape::Line => vec![((0.0, 1.0), (1.0, 0.0))],
        AnnotationShape::Arrow => vec![
            ((0.0, 1.0), (1.0, 0.0)),
            ((1.0, 0.0), (0.4, 0.0)),
            ((1.0, 0.0), (1.0, 0.6)),
        ],
        AnnotationShape::Rectangle => closed(&[(0.0, 0.1), (1.0, 0.1), (1.0, 0.9), (0.0, 0.9)]),
        AnnotationShape::RoundedRectangle => closed(&[
            (0.25, 0.1),
            (0.75, 0.1),
            (1.0, 0.3),
            (1.0, 0.7),
            (0.75, 0.9),
            (0.25, 0.9),
            (0.0, 0.7),
            (0.0, 0.3),
        ]),
        AnnotationShape::Ellipse => closed(&ellipse_points()),
    }
}

fn ellipse_points() -> Vec<Point> {
    (0..ELLIPSE_SIDES)
        .map(|step| {
            let angle = step as f32 / ELLIPSE_SIDES as f32 * std::f32::consts::TAU;
            (0.5 + 0.5 * angle.cos(), 0.5 + 0.35 * angle.sin())
        })
        .collect()
}

fn polyline(points: &[Point]) -> Vec<Segment> {
    points.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// Comme `polyline`, avec un segment de plus du dernier point au premier.
fn closed(points: &[Point]) -> Vec<Segment> {
    let mut segments = polyline(points);
    if let (Some(first), Some(last)) = (points.first(), points.last()) {
        segments.push((*last, *first));
    }
    segments
}

fn distance_to_segment(point: Point, (from, to): Segment) -> f32 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length_squared = dx * dx + dy * dy;
    let along = if length_squared == 0.0 {
        0.0
    } else {
        (((point.0 - from.0) * dx + (point.1 - from.1) * dy) / length_squared).clamp(0.0, 1.0)
    };
    (point.0 - (from.0 + along * dx)).hypot(point.1 - (from.1 + along * dy))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: usize = 32;

    fn painted(shape: AnnotationShape) -> Vec<u32> {
        let mut pixels = vec![0; SIZE * SIZE];
        paint_sign(&mut pixels, SIZE, shape, 1, 2);
        pixels
    }

    #[test]
    fn every_shape_has_its_own_sign_in_the_free_corner() {
        let signs: Vec<Vec<u32>> = AnnotationShape::ALL.into_iter().map(painted).collect();
        for (index, sign) in signs.iter().enumerate() {
            assert!(sign.contains(&1), "le signe {index} est vide");
            assert!(signs[index + 1..].iter().all(|other| other != sign));
        }
    }

    #[test]
    fn a_sign_stays_inside_the_cursor_image_and_off_the_pencil_diagonal() {
        for shape in AnnotationShape::ALL {
            for (index, pixel) in painted(shape).into_iter().enumerate() {
                let (x, y) = (index % SIZE, index / SIZE);
                assert!(pixel == 0 || (x >= 17 && y >= 17), "pixel hors du coin");
            }
        }
    }
}
