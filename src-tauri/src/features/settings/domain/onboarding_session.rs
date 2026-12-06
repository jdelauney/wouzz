// L'accueil du premier lancement, vu comme une session : « Terminer » la clôt, toute autre
// fermeture (croix, Alt + F4) ferme Wouzz. Sans écrire dans les réglages, l'accueil revient au
// lancement suivant : cette règle vit ici, hors de Windows et de Tauri, pour se tester seule.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default)]
pub struct OnboardingSession {
    is_finished: AtomicBool,
}

impl OnboardingSession {
    /// Clôt la session ; `true` seulement la première fois (un double clic sur « Terminer » ne
    /// doit pas démarrer deux fois l'icône).
    pub fn finish(&self) -> bool {
        !self.is_finished.swap(true, Ordering::SeqCst)
    }

    /// Vrai si la fenêtre se ferme sans « Terminer » : Wouzz ne reste pas sans icône ni fenêtre.
    pub fn closing_quits_wouzz(&self) -> bool {
        !self.is_finished.load(Ordering::SeqCst)
    }
}
