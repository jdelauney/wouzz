// US-030 (@integration) : les six formes d'annotation, calculées par le cœur. Zone inscrite d'un
// rectangle ou d'une ellipse dans tous les sens du glisser, forme trop petite écartée, pointe de
// flèche bornée, touches 1 à 6 retenues seulement pendant le maintien.

use wouzz_lib::features::overlay::AnnotationsState;
use wouzz_lib::features::overlay::domain::annotation::{Annotations, Pen, ScreenArea, StrokePoint};
use wouzz_lib::features::overlay::domain::annotation_shape::{
    AnnotationShape, PixelRect, arrow_head,
};

const SCREEN: ScreenArea = ScreenArea {
    left: 0,
    top: 0,
    right: 1920,
    bottom: 1080,
};

fn at(x: i32, y: i32) -> StrokePoint {
    StrokePoint { x, y }
}

/// Glisse de `from` à `to` avec `shape` et dit si une forme reste dessinée au relâchement.
fn drag(shape: AnnotationShape, from: StrokePoint, to: StrokePoint) -> bool {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, from, Pen::default(), shape);
    annotations.extend_stroke(to);
    annotations.end_stroke();
    annotations.drawable_on(SCREEN).count() == 1
}

// US-030-1 – Rectangle et ellipse : zone inscrite, quel que soit le sens du glisser
#[test]
fn inscribed_zone_is_the_same_in_every_direction() {
    let expected = PixelRect {
        left: 100.0,
        top: 50.0,
        right: 300.0,
        bottom: 200.0,
    };
    for (from, to) in [
        (at(100, 50), at(300, 200)),
        (at(300, 200), at(100, 50)),
        (at(300, 50), at(100, 200)),
        (at(100, 200), at(300, 50)),
    ] {
        assert_eq!(PixelRect::inscribed(from, to), expected);
    }
}

// US-030-3 – Un clic sans glisser, ou un glisser de 2 px, ne dessine rien
#[test]
fn a_shape_too_small_is_dropped() {
    for shape in AnnotationShape::ALL {
        assert!(!drag(shape, at(10, 10), at(10, 10)), "clic : {shape:?}");
        assert!(!drag(shape, at(10, 10), at(12, 10)), "2 px : {shape:?}");
    }
    for shape in AnnotationShape::ALL {
        assert!(drag(shape, at(10, 10), at(60, 40)), "glisser : {shape:?}");
    }
}

// US-030-1 – Une forme suit la souris : seuls l'appui et la position courante comptent
#[test]
fn a_shape_follows_the_pointer_with_two_points() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), Pen::default(), AnnotationShape::Arrow);
    annotations.extend_stroke(at(50, 20));
    annotations.extend_stroke(at(90, 60));
    let stroke = annotations.drawable_on(SCREEN).next().unwrap();
    assert_eq!(stroke.points(), [at(10, 10), at(90, 60)]);
    assert_eq!(stroke.shape(), AnnotationShape::Arrow);
}

// US-030-1 – Flèche très courte : la pointe reste lisible, sans dépasser le trait
#[test]
fn the_arrow_head_never_exceeds_the_shaft() {
    for length in [1, 4, 8, 40, 400] {
        let (start, end) = (at(100, 100), at(100 + length, 100));
        let head = arrow_head(start, end, 4.0).expect("deux points distincts");
        for (x, y) in head.wings {
            let distance = (x - end.x as f32).hypot(y - end.y as f32);
            assert!(distance <= length as f32 + 0.001, "longueur {length}");
            assert!(distance > 0.0);
            assert!(
                x >= start.x as f32 - 0.001,
                "la pointe passe derrière l'appui"
            );
        }
    }
    assert!(arrow_head(at(5, 5), at(5, 5), 4.0).is_none());
}

// US-030-1 – Les touches 1 à 6 choisissent les formes dans l'ordre
#[test]
fn keys_one_to_six_choose_the_shapes_in_order() {
    for (offset, shape) in AnnotationShape::ALL.into_iter().enumerate() {
        assert_eq!(AnnotationShape::from_key(0x31 + offset as u32), Some(shape));
    }
    assert_eq!(AnnotationShape::from_key(0x30), None);
    assert_eq!(AnnotationShape::from_key(0x37), None);
    assert_eq!(AnnotationShape::from_key(0x41), None);
}

// US-030-1 – Les touches 1 à 6 ne sont retenues que pendant le maintien du raccourci
#[test]
fn digit_keys_are_kept_only_while_holding() {
    let state = AnnotationsState::default();
    assert!(!state.keep_shape_key(0x31, true));
    state.set_holding(true);
    assert!(state.keep_shape_key(0x35, true));
    assert_eq!(state.shape(), AnnotationShape::RoundedRectangle);
    assert!(!state.keep_shape_key(0x39, true));
    state.set_holding(false);
    assert!(!state.keep_shape_key(0x31, true));
    assert_eq!(state.shape(), AnnotationShape::RoundedRectangle);
}
