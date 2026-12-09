// Molette et forme d'annotation (T76) : pendant le maintien du raccourci, un cran change la forme.
// Règle pure, sans Windows : le hook souris y envoie le mouvement lu, le cumul des crans fins est
// gardé par l'appelant entre deux appels.

/// Mouvement d'un cran entier de molette (`WHEEL_DELTA`) ; un pavé tactile en envoie des fractions.
pub const WHEEL_NOTCH: i32 = 120;

/// Ajoute `delta` au reste déjà cumulé et dit combien de crans entiers en sortent (positif : vers l'avant),
/// avec le nouveau reste. Un mouvement de sens contraire au reste repart de zéro : tourner dans l'autre
/// sens ne doit pas d'abord « rembourser » le sens précédent.
pub fn wheel_steps(rest: i32, delta: i32) -> (i32, i32) {
    let base = if rest.signum() * delta.signum() < 0 {
        0
    } else {
        rest
    };
    let total = base.saturating_add(delta);
    (total / WHEEL_NOTCH, total % WHEEL_NOTCH)
}

#[cfg(test)]
mod tests {
    use super::wheel_steps;

    #[test]
    fn a_whole_notch_is_one_step_in_its_direction() {
        assert_eq!(wheel_steps(0, 120), (1, 0));
        assert_eq!(wheel_steps(0, -120), (-1, 0));
        assert_eq!(wheel_steps(0, 240), (2, 0));
    }

    #[test]
    fn fine_notches_add_up_until_a_whole_notch() {
        assert_eq!(wheel_steps(0, 50), (0, 50));
        assert_eq!(wheel_steps(50, 50), (0, 100));
        assert_eq!(wheel_steps(100, 50), (1, 30));
        assert_eq!(wheel_steps(-100, -50), (-1, -30));
    }

    #[test]
    fn the_opposite_direction_starts_again_from_zero() {
        assert_eq!(wheel_steps(100, -50), (0, -50));
        assert_eq!(wheel_steps(-100, 120), (1, 0));
    }

    #[test]
    fn no_movement_changes_nothing() {
        assert_eq!(wheel_steps(0, 0), (0, 0));
        assert_eq!(wheel_steps(70, 0), (0, 70));
    }
}
