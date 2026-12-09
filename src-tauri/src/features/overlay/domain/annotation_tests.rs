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
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
    assert!(!annotations.has_strokes());
    assert!(annotations.end_stroke());
    assert_eq!(annotations.drawable_on(SCREEN).count(), 0);
}

#[test]
fn a_stroke_is_drawn_from_its_second_point() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
    assert!(annotations.extend_stroke(at(20, 10)));
    assert!(annotations.has_strokes());
    assert!(!annotations.end_stroke());
    assert_eq!(annotations.drawable_on(SCREEN).count(), 1);
}

#[test]
fn points_too_close_to_the_previous_one_are_merged() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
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
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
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
    annotations.begin_stroke(SCREEN, at(1900, 500), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(2000, 500));
    assert_eq!(annotations.drawable_on(SCREEN).count(), 1);
    assert_eq!(annotations.drawable_on(SECOND_SCREEN).count(), 0);
}

#[test]
fn a_new_stroke_closes_the_previous_one() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(30, 10));
    annotations.begin_stroke(SCREEN, at(100, 100), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(130, 100));
    assert_eq!(annotations.drawable_on(SCREEN).count(), 2);
}

#[test]
fn clear_removes_every_stroke() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(30, 10));
    annotations.clear();
    assert!(!annotations.has_strokes());
    assert!(!annotations.extend_stroke(at(60, 10)));
}

#[test]
fn strokes_of_unplugged_screens_are_removed() {
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(30, 10));
    annotations.end_stroke();
    annotations.begin_stroke(SECOND_SCREEN, at(2000, 10), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(2030, 10));
    assert_eq!(annotations.open_screen(), Some(SECOND_SCREEN));
    assert!(annotations.remove_off_screens(&[SCREEN]));
    assert_eq!(annotations.drawable_on(SCREEN).count(), 1);
    assert_eq!(annotations.open_screen(), None);
    assert!(!annotations.extend_stroke(at(2060, 10)));
    assert!(!annotations.remove_off_screens(&[SCREEN]));
}

fn pen() -> Pen {
    Pen::default()
}

#[test]
fn the_look_scales_with_the_screen() {
    let look = StrokeLook::scaled(1.5);
    assert_eq!(look.thickness(&Pen::default()), 6.0);
    assert_eq!(look.outline_width, 3.0);
}

#[test]
fn the_tutorial_pen_is_the_coral_red_4_px_stroke_from_before_the_settings() {
    let pen = Pen::default();
    assert_eq!(
        (pen.color.red, pen.color.green, pen.color.blue),
        (0xe9, 0x50, 0x4d)
    );
    assert_eq!(pen.thickness, 4);
}

#[test]
fn a_stroke_keeps_the_pen_it_started_with() {
    let blue_pen = Pen::from_appearance(&AnnotationsAppearance {
        color: crate::features::settings::domain::appearance::PaletteColor::Bleu,
        thickness: 8,
        ..AnnotationsAppearance::tutorial()
    });
    let mut annotations = Annotations::default();
    annotations.begin_stroke(SCREEN, at(10, 10), pen(), AnnotationShape::Free);
    annotations.extend_stroke(at(30, 10));
    annotations.begin_stroke(SCREEN, at(10, 50), blue_pen, AnnotationShape::Free);
    annotations.extend_stroke(at(30, 50));
    let pens: Vec<Pen> = annotations.drawable_on(SCREEN).map(Stroke::pen).collect();
    assert_eq!(pens, [Pen::default(), blue_pen]);
}
