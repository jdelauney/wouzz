// La pause et la reprise d'un enregistrement, depuis la barre. Même garde que « Arrêter » : un appui
// de trop (double clic, démarrage ou arrêt en cours) est ignoré.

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
