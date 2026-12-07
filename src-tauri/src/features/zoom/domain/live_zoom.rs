// Règles du zoom en direct, sans Windows : grossissement visé (1,5 à 4 par pas de 0,5), fondu du
// grossissement affiché (environ 0,3 s, `docs/design.md` § 10) et décalage qui garde la zone grossie
// dans l'écran du curseur (aucune bande noire).

/// Plus petit et plus grand grossissement visé, et pas entre les deux.
pub const MIN_LEVEL: f32 = 1.5;
pub const MAX_LEVEL: f32 = 4.0;
pub const LEVEL_STEP: f32 = 0.5;
/// Grossissement du premier usage.
pub const DEFAULT_LEVEL: f32 = 2.0;
/// Durée d'un fondu, d'un grossissement à l'autre.
pub const TRANSITION_SECONDS: f32 = 0.3;

/// Ramène un grossissement demandé à la grille permise : borné, au demi le plus proche.
pub fn snap_level(level: f32) -> f32 {
    if !level.is_finite() {
        return DEFAULT_LEVEL;
    }
    ((level / LEVEL_STEP).round() * LEVEL_STEP).clamp(MIN_LEVEL, MAX_LEVEL)
}

/// Un cran de molette dans Windows (`WHEEL_DELTA`).
pub const WHEEL_NOTCH: i32 = 120;

/// Cumule un mouvement de molette et en tire les crans entiers : renvoie (crans, reste à garder).
/// Les molettes de précision envoient des deltas inférieurs à un cran : le reste s'accumule jusqu'au
/// cran suivant. Un changement de sens abandonne le reste de l'ancien sens.
pub fn wheel_notches(remainder: i32, delta: i32) -> (i32, i32) {
    let carried = if remainder.signum() == delta.signum() {
        remainder
    } else {
        0
    };
    let total = carried.saturating_add(delta);
    (total / WHEEL_NOTCH, total % WHEEL_NOTCH)
}

/// Grossissement après `notches` crans (positif : vers l'avant, donc plus fort), borné à la grille.
pub fn level_after_notches(level: f32, notches: i32) -> f32 {
    snap_level(level + LEVEL_STEP * notches as f32)
}

/// Un écran en pixels du bureau (le coin bas-droit est exclu, comme pour un `RECT` de Windows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Ce que Windows doit afficher à cet instant : grossissement et coin haut-gauche de la zone
/// visible, en pixels du bureau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomFrame {
    pub level: f32,
    pub offset_x: i32,
    pub offset_y: i32,
}

/// Fondu en cours : du grossissement `from` à `to`, `elapsed` secondes après son début.
#[derive(Clone, Copy, Debug)]
struct Transition {
    from: f32,
    to: f32,
    elapsed: f32,
}

impl Transition {
    fn current(&self) -> f32 {
        let progress = (self.elapsed / TRANSITION_SECONDS).clamp(0.0, 1.0);
        let eased = progress * progress * (3.0 - 2.0 * progress);
        self.from + (self.to - self.from) * eased
    }

    fn is_finished(&self) -> bool {
        self.elapsed >= TRANSITION_SECONDS
    }
}

/// Le zoom en direct : grossissement visé, et grossissement affiché qui le rejoint en douceur.
#[derive(Clone, Debug)]
pub struct LiveZoom {
    target: f32,
    is_zooming: bool,
    transition: Transition,
}

impl LiveZoom {
    /// Au repos (grossissement 1), avec le grossissement visé donné (ramené à la grille permise).
    pub fn new(target: f32) -> Self {
        Self {
            target: snap_level(target),
            is_zooming: false,
            transition: Transition {
                from: 1.0,
                to: 1.0,
                elapsed: TRANSITION_SECONDS,
            },
        }
    }

    /// Grossissement affiché à cet instant (1 au repos).
    pub fn shown_level(&self) -> f32 {
        self.transition.current()
    }

    /// Zoom arrêté et fondu de retour terminé : plus rien à transformer.
    pub fn is_at_rest(&self) -> bool {
        !self.is_zooming && self.transition.is_finished() && self.transition.to <= 1.0
    }

    /// Démarre ou arrête le zoom. Le fondu repart de la valeur affichée : un double appui rapide
    /// repart dans l'autre sens sans à-coup.
    pub fn set_zooming(&mut self, is_zooming: bool) {
        if self.is_zooming != is_zooming {
            self.is_zooming = is_zooming;
            self.retarget();
        }
    }

    /// Change le grossissement visé ; pendant le zoom, l'affichage le rejoint en douceur.
    pub fn set_target(&mut self, level: f32) {
        let level = snap_level(level);
        if level != self.target {
            self.target = level;
            if self.is_zooming {
                self.retarget();
            }
        }
    }

    /// Fait avancer le fondu de `seconds` secondes.
    pub fn advance(&mut self, seconds: f32) {
        self.transition.elapsed += seconds.max(0.0);
    }

    /// Transformation à afficher : le curseur au centre de la zone visible, ramenée dans l'écran.
    pub fn frame(&self, cursor: (i32, i32), screen: ScreenRect) -> ZoomFrame {
        let level = self.shown_level();
        ZoomFrame {
            level,
            offset_x: visible_origin(cursor.0, screen.left, screen.right, level),
            offset_y: visible_origin(cursor.1, screen.top, screen.bottom, level),
        }
    }

    fn retarget(&mut self) {
        self.transition = Transition {
            from: self.shown_level(),
            to: if self.is_zooming { self.target } else { 1.0 },
            elapsed: 0.0,
        };
    }
}

/// Début de la zone visible sur un axe : centrée sur le curseur, puis ramenée dans `[start, end)`.
/// L'arrondi vers le bas ne sort jamais la zone de l'écran.
fn visible_origin(cursor: i32, start: i32, end: i32, level: f32) -> i32 {
    let visible = (end - start) as f32 / level;
    let wanted = cursor as f32 - visible / 2.0;
    let furthest = end as f32 - visible;
    wanted.min(furthest).max(start as f32).floor() as i32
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

    fn zoomed_at_rest_target(level: f32) -> LiveZoom {
        let mut zoom = LiveZoom::new(level);
        zoom.set_zooming(true);
        zoom.advance(TRANSITION_SECONDS);
        zoom
    }

    #[test]
    fn levels_are_bounded_and_stepped() {
        assert_eq!(snap_level(1.0), 1.5);
        assert_eq!(snap_level(9.0), 4.0);
        assert_eq!(snap_level(2.3), 2.5);
        assert_eq!(snap_level(2.2), 2.0);
        assert_eq!(snap_level(f32::NAN), DEFAULT_LEVEL);
    }

    #[test]
    fn a_notch_forward_adds_a_step_and_backward_removes_one() {
        assert_eq!(level_after_notches(2.0, 1), 2.5);
        assert_eq!(level_after_notches(2.0, -1), 1.5);
        assert_eq!(level_after_notches(2.0, 0), 2.0);
    }

    #[test]
    fn the_wheel_never_leaves_the_bounds() {
        assert_eq!(level_after_notches(4.0, 1), 4.0);
        assert_eq!(level_after_notches(1.5, -1), 1.5);
        assert_eq!(level_after_notches(3.0, 10), 4.0);
        assert_eq!(level_after_notches(3.0, -10), 1.5);
    }

    #[test]
    fn precision_wheel_deltas_add_up_to_a_notch() {
        assert_eq!(wheel_notches(0, 120), (1, 0));
        assert_eq!(wheel_notches(0, -240), (-2, 0));
        assert_eq!(wheel_notches(0, 40), (0, 40));
        assert_eq!(wheel_notches(80, 40), (1, 0));
        assert_eq!(wheel_notches(-80, -60), (-1, -20));
    }

    #[test]
    fn a_change_of_direction_drops_the_old_remainder() {
        assert_eq!(wheel_notches(100, -40), (0, -40));
    }

    #[test]
    fn the_zoom_is_centered_on_the_cursor() {
        let zoom = zoomed_at_rest_target(2.0);
        let frame = zoom.frame((960, 540), SCREEN);
        assert_eq!(
            (frame.level, frame.offset_x, frame.offset_y),
            (2.0, 480, 270)
        );
    }

    #[test]
    fn a_corner_at_three_times_shows_no_black_band() {
        let zoom = zoomed_at_rest_target(3.0);
        // Écran 1920x1080 à 3 fois : zone visible de 640x360.
        let bottom_right = zoom.frame((1919, 1079), SCREEN);
        assert_eq!((bottom_right.offset_x, bottom_right.offset_y), (1280, 720));
        let top_left = zoom.frame((0, 0), SCREEN);
        assert_eq!((top_left.offset_x, top_left.offset_y), (0, 0));
    }

    #[test]
    fn a_screen_away_from_the_origin_keeps_the_zone_inside_it() {
        let zoom = zoomed_at_rest_target(2.0);
        let right_screen = ScreenRect {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        let frame = zoom.frame((3839, 1079), right_screen);
        assert_eq!((frame.offset_x, frame.offset_y), (2880, 540));
        let frame = zoom.frame((1920, 0), right_screen);
        assert_eq!((frame.offset_x, frame.offset_y), (1920, 0));
    }

    #[test]
    fn the_shown_level_reaches_the_target_in_a_third_of_a_second_without_overshoot() {
        let mut zoom = LiveZoom::new(4.0);
        zoom.set_zooming(true);
        let mut previous = zoom.shown_level();
        assert_eq!(previous, 1.0);
        for _ in 0..30 {
            zoom.advance(0.01);
            let level = zoom.shown_level();
            assert!(level >= previous && level <= 4.0);
            previous = level;
        }
        assert!((zoom.shown_level() - 4.0).abs() < 1e-4);
    }

    #[test]
    fn stopping_returns_to_one_then_rests() {
        let mut zoom = zoomed_at_rest_target(2.0);
        assert!(!zoom.is_at_rest());
        zoom.set_zooming(false);
        assert!(!zoom.is_at_rest());
        zoom.advance(TRANSITION_SECONDS);
        assert_eq!(zoom.shown_level(), 1.0);
        assert!(zoom.is_at_rest());
    }

    #[test]
    fn a_quick_double_press_turns_around_without_a_jump() {
        let mut zoom = LiveZoom::new(2.0);
        zoom.set_zooming(true);
        zoom.advance(0.1);
        let before = zoom.shown_level();
        zoom.set_zooming(false);
        assert_eq!(zoom.shown_level(), before);
        zoom.advance(0.05);
        assert!(zoom.shown_level() < before);
        zoom.set_zooming(true);
        let turned = zoom.shown_level();
        zoom.advance(0.05);
        assert!(zoom.shown_level() > turned);
    }

    #[test]
    fn a_new_target_during_the_zoom_fades_from_the_shown_level() {
        let mut zoom = zoomed_at_rest_target(2.0);
        zoom.set_target(3.0);
        assert_eq!(zoom.shown_level(), 2.0);
        zoom.advance(TRANSITION_SECONDS);
        assert_eq!(zoom.shown_level(), 3.0);
    }
}
