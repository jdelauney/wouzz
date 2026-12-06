// L'accueil du premier lancement, vu comme une session : « Terminer » la clôt ; la croix (ou
// Alt + F4) ferme Wouzz, sauf si l'icône a déjà démarré (délai de chargement dépassé). Sans écrire
// dans les réglages, l'accueil revient au lancement suivant. Ces règles vivent ici, hors de Windows
// et de Tauri, pour se tester seules.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default)]
pub struct OnboardingSession {
    is_finished: AtomicBool,
    has_wouzz_started: AtomicBool,
}

impl OnboardingSession {
    /// Clôt la session ; `true` seulement la première fois (un double clic sur « Terminer » ne
    /// doit rien rejouer).
    pub fn finish(&self) -> bool {
        !self.is_finished.swap(true, Ordering::SeqCst)
    }

    /// Note que l'icône et les effets démarrent ; `true` seulement la première fois : en aucun cas
    /// l'icône ne démarre deux fois (délai dépassé, puis « Terminer »).
    pub fn start_wouzz(&self) -> bool {
        !self.has_wouzz_started.swap(true, Ordering::SeqCst)
    }

    /// Vrai si la fenêtre se ferme sans « Terminer » ni icône déjà démarrée : Wouzz ne reste pas
    /// sans icône ni fenêtre.
    pub fn closing_quits_wouzz(&self) -> bool {
        !self.is_finished.load(Ordering::SeqCst) && !self.has_wouzz_started.load(Ordering::SeqCst)
    }

    /// Vrai tant que l'accueil n'est pas clos : une page qui s'affiche en retard peut le montrer.
    pub fn can_show_window(&self) -> bool {
        !self.is_finished.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_only_works_once() {
        let session = OnboardingSession::default();
        assert!(session.finish());
        assert!(!session.finish());
    }

    #[test]
    fn wouzz_never_starts_twice() {
        let session = OnboardingSession::default();
        assert!(session.start_wouzz());
        assert!(!session.start_wouzz());
    }

    #[test]
    fn closing_quits_wouzz_only_while_nothing_has_started() {
        let fresh = OnboardingSession::default();
        assert!(fresh.closing_quits_wouzz());

        let started = OnboardingSession::default();
        started.start_wouzz();
        assert!(!started.closing_quits_wouzz());

        let finished = OnboardingSession::default();
        finished.finish();
        assert!(!finished.closing_quits_wouzz());
    }

    #[test]
    fn late_page_still_shows_after_the_load_timeout_but_not_after_finish() {
        let session = OnboardingSession::default();
        session.start_wouzz();
        assert!(session.can_show_window());
        session.finish();
        assert!(!session.can_show_window());
    }
}
