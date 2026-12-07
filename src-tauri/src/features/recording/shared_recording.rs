// La session d'enregistrement partagée entre le menu de l'icône, le raccourci, la barre et les
// surveillances : une seule session, derrière un verrou.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use super::Recorder;
use super::disk_guard::DiskGuard;
use super::infrastructure::screen_recorder::ScreenRecorder;
use super::session::RecordingSession;
use super::{SystemSoundOption, VoiceLossKind};
use crate::features::camera::bubble_tracking::BubbleTracking;
use crate::features::captions::CaptionService;
use crate::features::zoom::LiveZoomState;

/// Attente maximale d'un appui quand une surveillance tient la session : son coup d'œil dure des
/// microsecondes, un démarrage ou un arrêt dure bien plus et fait ignorer l'appui.
const BRIEF_WAIT: Duration = Duration::from_millis(20);

#[derive(Clone)]
pub struct SharedRecording(Arc<Mutex<RecordingSession>>);

impl SharedRecording {
    /// Session branchée sur l'écran de Windows, avec la surveillance de l'espace disque ; la vidéo
    /// reprend la zone du zoom en direct, et l'option « Son du PC » est lue à chaque démarrage.
    pub fn for_screen(
        disk_guard: DiskGuard,
        zoom: LiveZoomState,
        system_sound: SystemSoundOption,
        captions: CaptionService,
        bubble: BubbleTracking,
    ) -> Self {
        let recorder = ScreenRecorder::new(zoom, system_sound, captions, bubble);
        let session = RecordingSession::new(Box::new(recorder));
        Self::from_session(session.with_disk_guard(disk_guard))
    }

    pub fn with_recorder(recorder: Box<dyn Recorder>) -> Self {
        Self::from_session(RecordingSession::new(recorder))
    }

    pub fn from_session(session: RecordingSession) -> Self {
        Self(Arc::new(Mutex::new(session)))
    }

    /// Un enregistrement est-il en cours ? (Faux aussi pendant un démarrage ou un arrêt.)
    pub fn is_recording(&self) -> bool {
        self.0
            .lock()
            .is_ok_and(|session| session.state().is_recording())
    }

    /// L'enregistrement est-il en pause ? (Reste vrai pendant le compte à rebours de reprise.)
    pub fn is_paused(&self) -> bool {
        self.0
            .lock()
            .is_ok_and(|session| session.state().is_paused())
    }

    /// La capture s'est-elle arrêtée seule ? Sans attendre : pendant un démarrage ou un arrêt, la
    /// réponse est « non » (la mesure suivante répondra).
    pub fn has_capture_ended(&self) -> bool {
        self.try_lock()
            .is_some_and(|session| session.has_capture_ended())
    }

    /// Le micro a-t-il disparu ? Sans attendre, comme `has_capture_ended`.
    pub fn has_lost_voice(&self) -> bool {
        self.try_lock()
            .is_some_and(|session| session.has_lost_voice())
    }

    /// La raison de la voix perdue, si elle l'est. Attend la session : sert à choisir la notification,
    /// depuis un fil de surveillance qui ne tient aucun verrou.
    pub fn voice_loss_waiting(&self) -> Option<VoiceLossKind> {
        self.lock_waiting().voice_loss()
    }

    /// Prend la session et attend qu'un démarrage ou un arrêt en cours se termine.
    pub(super) fn lock_waiting(&self) -> MutexGuard<'_, RecordingSession> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Prend la session sans attendre ; `None` si un démarrage ou un arrêt est en cours.
    pub(super) fn try_lock(&self) -> Option<MutexGuard<'_, RecordingSession>> {
        match self.0.try_lock() {
            Ok(session) => Some(session),
            Err(TryLockError::WouldBlock) => None,
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
        }
    }

    /// Comme `try_lock`, mais attend un court instant : une surveillance qui tient la session le
    /// temps de son coup d'œil ne doit pas faire ignorer un appui (« Arrêter »). Un démarrage ou un
    /// arrêt en cours dépasse ce délai : l'appui est alors ignoré comme avant.
    pub(super) fn try_lock_briefly(&self) -> Option<MutexGuard<'_, RecordingSession>> {
        let deadline = Instant::now() + BRIEF_WAIT;
        loop {
            if let Some(session) = self.try_lock() {
                return Some(session);
            }
            if Instant::now() >= deadline {
                return None;
            }
            thread::yield_now();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::mpsc;

    use super::*;
    use crate::features::recording::{RecorderError, ScreenTarget};

    /// Enregistreur qui ne fait rien : seul le verrou de la session est en jeu.
    struct Idle;

    impl Recorder for Idle {
        fn start(&mut self, _file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
            Ok(())
        }

        fn stop(&mut self) -> Result<(), RecorderError> {
            Ok(())
        }
    }

    /// Un fil tient la session `hold` (une surveillance qui prend son coup d'œil) pendant que
    /// `try_lock_briefly` est appelé : la session est rendue dès que le fil la lâche.
    #[test]
    fn a_short_glance_by_a_watch_does_not_hide_the_session() {
        let shared = SharedRecording::with_recorder(Box::new(Idle));
        let holder = shared.clone();
        let (held, is_held) = mpsc::channel();
        let glance = thread::spawn(move || {
            let _session = holder.lock_waiting();
            let _ = held.send(());
            thread::sleep(Duration::from_millis(1));
        });
        is_held.recv().expect("la session est tenue");
        assert!(shared.try_lock_briefly().is_some());
        glance.join().expect("coup d'œil terminé");
    }

    /// Un démarrage ou un arrêt, lui, dure plus longtemps que l'attente : l'appui est ignoré.
    #[test]
    fn a_long_operation_still_makes_the_press_ignored() {
        let shared = SharedRecording::with_recorder(Box::new(Idle));
        let holder = shared.clone();
        let (held, is_held) = mpsc::channel();
        let operation = thread::spawn(move || {
            let _session = holder.lock_waiting();
            let _ = held.send(());
            thread::sleep(Duration::from_millis(300));
        });
        is_held.recv().expect("la session est tenue");
        assert!(shared.try_lock_briefly().is_none());
        operation.join().expect("opération terminée");
    }
}
