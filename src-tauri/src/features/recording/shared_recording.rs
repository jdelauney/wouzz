// La session d'enregistrement partagée entre le menu de l'icône, le raccourci, la barre et les
// surveillances : une seule session, derrière un verrou.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use super::Recorder;
use super::disk_guard::DiskGuard;
use super::infrastructure::screen_recorder::ScreenRecorder;
use super::recording_service::RecordingService;
use super::session::RecordingSession;
use super::{MicrophoneOption, SystemSoundOption, VoiceLossKind};
use crate::features::camera::bubble_tracking::BubbleTracking;
use crate::features::captions::CaptionService;
use crate::features::zoom::LiveZoomState;

/// Attente maximale d'un appui quand une surveillance tient la session : son coup d'œil dure des
/// microsecondes, un démarrage ou un arrêt dure bien plus et fait ignorer l'appui.
const BRIEF_WAIT: Duration = Duration::from_millis(20);

/// Ce que le panneau montre de l'enregistrement : une prise est-elle en cours, et est-elle en pause ?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordingFlags {
    pub is_recording: bool,
    pub is_paused: bool,
}

/// Le dernier état lu sans attendre, rangé dans deux atomiques : le panneau le lit sur le fil principal,
/// qui ne doit pas attendre la session. Mis à jour à chaque lecture réussie, sous le verrou.
#[derive(Default)]
struct LastKnown {
    is_recording: AtomicBool,
    is_paused: AtomicBool,
}

impl LastKnown {
    fn store(&self, flags: RecordingFlags) {
        self.is_recording
            .store(flags.is_recording, Ordering::Release);
        self.is_paused.store(flags.is_paused, Ordering::Release);
    }

    fn load(&self) -> RecordingFlags {
        RecordingFlags {
            is_recording: self.is_recording.load(Ordering::Acquire),
            is_paused: self.is_paused.load(Ordering::Acquire),
        }
    }
}

#[derive(Clone)]
pub struct SharedRecording {
    session: Arc<Mutex<RecordingSession>>,
    last_known: Arc<LastKnown>,
    /// Nombre de démarrages en cours, un par marque rendue. Le verrou de la session est tenu pendant
    /// le compte à rebours : seul ce compteur dit alors que le micro va être pris. Un second démarrage
    /// qui se termine ne doit pas faire croire que le premier a fini.
    starts_in_progress: Arc<AtomicUsize>,
}

/// Retire un démarrage du compte en tombant, y compris si le démarrage s'interrompt.
pub struct StartingMark(Arc<AtomicUsize>);

impl Drop for StartingMark {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

impl SharedRecording {
    /// Session branchée sur l'écran de Windows, avec la surveillance de l'espace disque ; la vidéo
    /// reprend la zone du zoom en direct, et les options « Son du PC » et micro sont lues à chaque démarrage.
    pub fn for_screen(
        disk_guard: DiskGuard,
        zoom: LiveZoomState,
        system_sound: SystemSoundOption,
        microphone: MicrophoneOption,
        captions: CaptionService,
        bubble: BubbleTracking,
    ) -> Self {
        let recorder = ScreenRecorder::new(zoom, system_sound, microphone, captions, bubble);
        let session = RecordingSession::new(Box::new(recorder));
        Self::from_session(session.with_disk_guard(disk_guard))
    }

    pub fn with_recorder(recorder: Box<dyn Recorder>) -> Self {
        Self::from_session(RecordingSession::new(recorder))
    }

    pub fn from_session(session: RecordingSession) -> Self {
        Self {
            session: Arc::new(Mutex::new(session)),
            last_known: Arc::default(),
            starts_in_progress: Arc::default(),
        }
    }

    /// Compte un démarrage en cours jusqu'à la chute de la marque rendue ; deux démarrages peuvent se
    /// chevaucher, chacun tient son compte.
    pub(super) fn mark_starting(&self) -> StartingMark {
        self.starts_in_progress.fetch_add(1, Ordering::AcqRel);
        StartingMark(Arc::clone(&self.starts_in_progress))
    }

    /// Le micro est-il pris, ou sur le point de l'être (démarrage, enregistrement, pause) ? Sans
    /// attendre : sert la jauge du panneau, qui ne doit jamais garder le micro ouvert alors.
    pub fn is_using_microphone(&self) -> bool {
        let flags = self.recording_flags_now();
        self.starts_in_progress.load(Ordering::Acquire) > 0 || flags.is_recording || flags.is_paused
    }

    /// Un enregistrement est-il en cours ? Attend la session : pendant un démarrage ou un arrêt, la
    /// réponse vaut l'état une fois cette opération finie. À ne pas appeler depuis le fil principal.
    pub fn is_recording(&self) -> bool {
        self.session
            .lock()
            .is_ok_and(|session| session.state().is_recording())
    }

    /// L'enregistrement est-il en pause ? (Reste vrai pendant le compte à rebours de reprise.)
    pub fn is_paused(&self) -> bool {
        self.session
            .lock()
            .is_ok_and(|session| session.state().is_paused())
    }

    /// L'état pour le panneau, lu sans attendre. Si un démarrage ou un arrêt tient la session, rend le
    /// dernier état connu : le panneau est republié à la fin de cette opération.
    pub fn recording_flags_now(&self) -> RecordingFlags {
        let Some(session) = self.try_lock() else {
            return self.last_known.load();
        };
        let state = session.state();
        let flags = RecordingFlags {
            is_recording: state.is_recording(),
            is_paused: state.is_paused(),
        };
        self.last_known.store(flags);
        flags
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
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Prend la session sans attendre ; `None` si un démarrage ou un arrêt est en cours.
    pub(super) fn try_lock(&self) -> Option<MutexGuard<'_, RecordingSession>> {
        match self.session.try_lock() {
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

/// Le service relaie la lecture du panneau : la session partagée reste sa seule source.
impl RecordingService {
    /// L'état pour le panneau, lu sans attendre (voir `SharedRecording::recording_flags_now`).
    pub fn recording_flags_now(&self) -> RecordingFlags {
        self.shared.recording_flags_now()
    }

    /// Le micro est-il pris, ou sur le point de l'être ? Lu sans attendre (voir `SharedRecording`).
    pub fn is_using_microphone(&self) -> bool {
        self.shared.is_using_microphone()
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

    /// Une session tenue par un démarrage ou un arrêt : la lecture pour le panneau rend aussitôt le
    /// dernier état connu, sans attendre la fin de l'opération.
    #[test]
    fn a_held_session_gives_the_last_known_state_at_once() {
        let shared = SharedRecording::with_recorder(Box::new(Idle));
        let known = RecordingFlags {
            is_recording: true,
            is_paused: true,
        };
        shared.last_known.store(known);
        let holder = shared.clone();
        let (held, is_held) = mpsc::channel();
        let (release, is_released) = mpsc::channel::<()>();
        let operation = thread::spawn(move || {
            let _session = holder.lock_waiting();
            let _ = held.send(());
            let _ = is_released.recv_timeout(Duration::from_secs(5));
        });
        is_held.recv().expect("la session est tenue");
        let started = Instant::now();
        let flags = shared.recording_flags_now();
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "la lecture a attendu la session"
        );
        assert_eq!(flags, known);
        let _ = release.send(());
        operation.join().expect("opération terminée");
    }

    /// Deux démarrages qui se chevauchent (second appui pendant la sonde) : la fin du second ne lâche
    /// pas le micro tant que le premier tient sa marque.
    #[test]
    fn the_end_of_a_second_start_keeps_the_microphone_taken_by_the_first() {
        let shared = SharedRecording::with_recorder(Box::new(Idle));
        let first = shared.mark_starting();
        let second = shared.mark_starting();
        drop(second);
        assert!(shared.is_using_microphone());
        drop(first);
        assert!(!shared.is_using_microphone());
    }
}
