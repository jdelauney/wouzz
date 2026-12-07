// La pause et la reprise d'un enregistrement, depuis la barre. Même garde que « Arrêter » : un appui
// de trop (double clic, démarrage ou arrêt en cours) est ignoré.

use std::sync::atomic::{AtomicBool, Ordering};

use super::ScreenTarget;
use super::recording_service::{RecordingService, ToggleOutcome};
use super::session::RecordingSession;

impl RecordingService {
    /// Met l'enregistrement en pause s'il est en cours. Un second appui (double clic) pendant la
    /// pause, ou pendant un démarrage ou un arrêt, est ignoré : une seule pause.
    pub fn pause(&self) -> ToggleOutcome {
        let Some(mut session) = self.shared.try_lock() else {
            return ToggleOutcome::Busy;
        };
        match session.pause() {
            Ok(()) => self.announce_pause(&session, true, ToggleOutcome::Paused),
            Err(_) => ToggleOutcome::Busy,
        }
    }

    /// Reprend l'enregistrement s'il est en pause ; sinon l'appui est ignoré.
    pub fn resume(&self) -> ToggleOutcome {
        let Some(mut session) = self.shared.try_lock() else {
            return ToggleOutcome::Busy;
        };
        match session.resume() {
            Ok(()) => self.announce_pause(&session, false, ToggleOutcome::Resumed),
            Err(_) => ToggleOutcome::Busy,
        }
    }

    /// L'enregistrement est-il en pause ? Reste vrai pendant le compte à rebours de reprise.
    pub fn is_paused(&self) -> bool {
        self.shared.is_paused()
    }

    /// L'entrée « Mettre en pause » / « Reprendre » du menu : met en pause, ou reprend après le compte
    /// à rebours. Sans enregistrement en cours, l'appui est ignoré.
    pub fn toggle_pause(&self) -> ToggleOutcome {
        if self.is_paused() {
            self.resume_after_countdown()
        } else {
            self.pause()
        }
    }

    /// « Reprendre » du créateur : « 3, 2, 1 » à l'écran, puis la reprise. La prise reste en pause
    /// pendant le compte à rebours (rien n'en entre dans la vidéo) et le verrou est rendu : « Arrêter »
    /// ou Ctrl + Maj + R arrêtent alors la vidéo, jusqu'à la pause. Un second appui pendant le compte
    /// à rebours est ignoré.
    pub fn resume_after_countdown(&self) -> ToggleOutcome {
        let Some(screen) = self.paused_screen() else {
            return ToggleOutcome::Busy;
        };
        if self.is_resuming.swap(true, Ordering::AcqRel) {
            return ToggleOutcome::Busy;
        }
        // Le drapeau retombe à la sortie, même si le compte à rebours plante.
        let _resuming = ResumingGuard(&self.is_resuming);
        self.controls.run_resume_countdown(screen);
        // Arrêtée pendant le compte à rebours, la prise n'est plus en pause : `resume` ignore l'appel.
        self.resume()
    }

    /// L'écran de la prise si elle est en pause (sans attendre : un arrêt en cours rend `None`).
    fn paused_screen(&self) -> Option<ScreenTarget> {
        let session = self.shared.try_lock()?;
        session.state().is_paused().then(|| session.screen())?
    }

    /// Dit à la barre où en est le chrono : figé à la durée enregistrée, ou reparti de là.
    fn announce_pause(
        &self,
        session: &RecordingSession,
        is_paused: bool,
        outcome: ToggleOutcome,
    ) -> ToggleOutcome {
        let recorded = session.recorded().unwrap_or_default();
        self.controls.set_pause(is_paused, recorded);
        outcome
    }
}

/// Remet `is_resuming` à faux à la sortie du compte à rebours, même si le fil plante : sinon la
/// reprise resterait bloquée jusqu'au redémarrage de Wouzz.
struct ResumingGuard<'a>(&'a AtomicBool);

impl Drop for ResumingGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
