// Le seul point de décision de la protection des fenêtres de contrôle contre la capture.
//
// Règle du projet : les fenêtres de contrôle (et le menu de l'icône) n'apparaissent jamais dans
// les vidéos. Cette règle reste vraie pour l'installeur : la variable de développement
// `WOUZZ_DEV_CAPTURE_CONTROLS` n'est compilée qu'en version debug (`debug_assertions`) ; en
// version de production, le code ne la lit jamais et la protection est toujours posée.

/// Nom de la variable de développement qui lève la protection (captures d'écran de l'interface).
#[cfg(debug_assertions)]
const DEV_VARIABLE: &str = "WOUZZ_DEV_CAPTURE_CONTROLS";

/// Vrai si les fenêtres de contrôle doivent être exclues de la capture. Toujours vrai hors debug.
#[cfg(not(debug_assertions))]
pub fn capture_protection_enabled() -> bool {
    true
}

/// Vrai si les fenêtres de contrôle doivent être exclues de la capture. En debug, la valeur `1`
/// de la variable de développement la lève, pour pouvoir photographier les fenêtres.
#[cfg(debug_assertions)]
pub fn capture_protection_enabled() -> bool {
    std::env::var(DEV_VARIABLE).as_deref() != Ok("1")
}

/// Au démarrage : dit dans le journal quand la protection est levée, pour qu'on ne l'oublie pas.
pub fn warn_if_lifted() {
    if !capture_protection_enabled() {
        eprintln!("protection contre la capture levée (développement)");
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    #[test]
    fn protection_is_lifted_only_by_the_exact_value_one() {
        // Un seul test touche à la variable : les tests tournent en parallèle dans le même processus.
        // SAFETY : aucun autre fil de ce binaire de test ne lit ou n'écrit l'environnement ici.
        unsafe { std::env::remove_var(DEV_VARIABLE) };
        assert!(capture_protection_enabled());
        // SAFETY : voir ci-dessus.
        unsafe { std::env::set_var(DEV_VARIABLE, "0") };
        assert!(capture_protection_enabled());
        // SAFETY : voir ci-dessus.
        unsafe { std::env::set_var(DEV_VARIABLE, "1") };
        assert!(!capture_protection_enabled());
        // SAFETY : voir ci-dessus.
        unsafe { std::env::remove_var(DEV_VARIABLE) };
    }
}
