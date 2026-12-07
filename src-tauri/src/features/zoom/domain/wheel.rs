// Règles de la molette pendant le zoom en direct : cumul des mouvements en crans entiers, et
// grossissement visé après ces crans. Sans Windows.

use super::live_zoom::{LEVEL_STEP, snap_level};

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
