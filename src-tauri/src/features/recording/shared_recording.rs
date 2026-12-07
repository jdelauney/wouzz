// La session d'enregistrement partagée entre le menu de l'icône, le raccourci, la barre et les
// surveillances : une seule session, derrière un verrou.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};

use super::Recorder;
use super::disk_guard::DiskGuard;
use super::infrastructure::screen_recorder::ScreenRecorder;
use super::session::RecordingSession;
use super::{SystemSoundOption, VoiceLossKind};
use crate::features::zoom::LiveZoomState;

#[derive(Clone)]
pub struct SharedRecording(Arc<Mutex<RecordingSession>>);

impl SharedRecording {
    /// Session branchée sur l'écran de Windows, avec la surveillance de l'espace disque ; la vidéo
    /// reprend la zone du zoom en direct, et l'option « Son du PC » est lue à chaque démarrage.
    pub fn for_screen(
        disk_guard: DiskGuard,
        zoom: LiveZoomState,
        system_sound: SystemSoundOption,
    ) -> Self {
        let session = RecordingSession::new(Box::new(ScreenRecorder::new(zoom, system_sound)));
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
}
