// La règle « la bulle caméra est-elle visible ? ». Pure : ne dépend ni de Windows ni de Tauri.

/// La bulle est visible quand l'interrupteur « Bulle caméra » est allumé ET que les effets sont actifs.
/// Effets coupés, l'interrupteur reste allumé mais la fenêtre est détruite (la webcam s'éteint) ;
/// elle revient avec les effets.
pub fn is_bubble_shown(is_switch_on: bool, effects_active: bool) -> bool {
    is_switch_on && effects_active
}

#[cfg(test)]
mod tests {
    use super::is_bubble_shown;

    #[test]
    fn bubble_is_shown_only_when_checked_and_effects_active() {
        assert!(is_bubble_shown(true, true));
        assert!(!is_bubble_shown(true, false));
        assert!(!is_bubble_shown(false, true));
        assert!(!is_bubble_shown(false, false));
    }
}
