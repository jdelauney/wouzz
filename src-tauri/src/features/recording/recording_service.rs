// Les cas d'usage d'un enregistrement : démarrer ou arrêter (menu, raccourci), arrêter seulement
// (barre, surveillances), terminer en quittant. Le service reçoit la session partagée, les
// fenêtres de contrôle et le notificateur ; tout ce qui dure (compte à rebours, encodeur) doit
// être appelé hors du fil de l'interface.

use std::io;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use super::capture_watch::CaptureWatch;
use super::domain::recording_state::RecordingState;
use super::infrastructure::system_context;
use super::session::{RecordingSession, SessionError, StartContext};
use super::shared_recording::SharedRecording;
use super::{
    MicrophoneGate, Notice, Notifier, RecorderError, RecordingControls, ScreenTarget,
    SystemSoundState, VoiceLossKind, VoicePlan,
};

/// Mesure de la capture, deux fois par seconde : un écran débranché se voit en moins d'une seconde.
const CAPTURE_CHECK_INTERVAL: Duration = Duration::from_millis(500);

/// Ce que fait une surveillance qui décide d'arrêter l'enregistrement ; dit si la vidéo a bien
/// été finalisée (le message au créateur ne part que dans ce cas).
pub type StopAction = Arc<dyn Fn() -> bool + Send + Sync>;

/// Ce qu'a donné un « démarrer ou arrêter ».
#[derive(Debug)]
pub enum ToggleOutcome {
    Started,
    Stopped,
    /// Un démarrage ou un arrêt était déjà en cours, ou rien à arrêter : cet appui est ignoré.
    Busy,
    /// Le créateur a annulé à l'avertissement du micro : rien n'a démarré, aucun fichier n'existe.
    Cancelled,
    Failed(SessionError),
}

#[derive(Clone)]
pub struct RecordingService {
    shared: SharedRecording,
    controls: Arc<dyn RecordingControls>,
    notifier: Arc<dyn Notifier>,
    capture_check_interval: Duration,
    /// Contrôle du micro avant le compte à rebours ; sans lui, la vidéo part toujours avec la voix.
    microphone_gate: Option<Arc<MicrophoneGate>>,
}

impl RecordingService {
    pub fn new(
        shared: SharedRecording,
        controls: Arc<dyn RecordingControls>,
        notifier: Arc<dyn Notifier>,
    ) -> Self {
        Self {
            shared,
            controls,
            notifier,
            capture_check_interval: CAPTURE_CHECK_INTERVAL,
            microphone_gate: None,
        }
    }

    /// Branche le contrôle du micro : avant chaque démarrage, un micro absent ou refusé par Windows
    /// donne lieu à un avertissement.
    pub fn with_microphone_gate(mut self, gate: Arc<MicrophoneGate>) -> Self {
        self.microphone_gate = Some(gate);
        self
    }

    /// Espace entre deux mesures de la capture (les tests le réduisent pour ne pas attendre).
    pub fn with_capture_check_interval(mut self, interval: Duration) -> Self {
        self.capture_check_interval = interval;
        self
    }

    /// Un enregistrement est-il en cours ? (Faux aussi pendant un démarrage ou un arrêt.)
    pub fn is_recording(&self) -> bool {
        self.shared.is_recording()
    }

    /// Un enregistrement est-il en cours ou en train de démarrer ? Attend la fin d'un démarrage ou
    /// d'un arrêt : à ne pas appeler depuis le fil principal.
    pub fn is_busy_waiting(&self) -> bool {
        self.shared.lock_waiting().state() != RecordingState::Ready
    }

    /// Ferme le compte à rebours et la barre (sortie de Wouzz).
    pub fn close_windows(&self) {
        self.controls.close_windows();
    }

    /// Démarre l'enregistrement s'il est prêt, l'arrête s'il est en cours.
    pub fn toggle(&self) -> ToggleOutcome {
        self.toggle_with(|| current_start_context(None))
    }

    /// Comme `toggle`, mais un démarrage enregistre `screen` s'il est donné (menu de l'icône : le
    /// curseur est alors sur la barre des tâches, l'écran de travail est celui retenu avant).
    pub fn toggle_on(&self, screen: Option<ScreenTarget>) -> ToggleOutcome {
        self.toggle_with(|| current_start_context(screen))
    }

    /// Comme `toggle`, avec le contexte du démarrage donné par l'appelant (lu seulement quand un
    /// démarrage a lieu : l'écran est celui du curseur à cet instant).
    pub fn toggle_with(
        &self,
        context: impl FnOnce() -> Result<StartContext, SessionError>,
    ) -> ToggleOutcome {
        let Some(mut session) = self.shared.try_lock() else {
            return ToggleOutcome::Busy;
        };
        if session.state().is_recording() {
            return self.stop_session(&mut session);
        }
        let Some(gate) = self.microphone_gate.clone() else {
            return self.start_with_voice(&mut session, context, true);
        };
        // L'avertissement attend le créateur aussi longtemps qu'il faut : le verrou est rendu, pour
        // que « Quitter », la barre et les surveillances ne restent pas bloqués derrière lui.
        drop(session);
        let has_voice = match gate.decide() {
            None => return ToggleOutcome::Busy,
            Some(VoicePlan::Cancelled) => return ToggleOutcome::Cancelled,
            Some(VoicePlan::WithVoice) => true,
            Some(VoicePlan::WithoutVoice) => false,
        };
        match self.shared.try_lock() {
            Some(mut session) => self.start_with_voice(&mut session, context, has_voice),
            None => ToggleOutcome::Busy,
        }
    }

    fn start_with_voice(
        &self,
        session: &mut RecordingSession,
        context: impl FnOnce() -> Result<StartContext, SessionError>,
        has_voice: bool,
    ) -> ToggleOutcome {
        match context() {
            Ok(context) => {
                session.choose_voice(has_voice);
                self.start_session(session, &context)
            }
            Err(error) => ToggleOutcome::Failed(error),
        }
    }

    /// Arrête l'enregistrement s'il est en cours ; ne démarre jamais. Sert la barre d'enregistrement :
    /// un double clic sur « Arrêter » ne doit pas relancer une prise. Un démarrage ou un arrêt en
    /// cours fait ignorer l'appui.
    pub fn stop(&self) -> ToggleOutcome {
        match self.shared.try_lock() {
            Some(mut session) => self.stop_if_recording(&mut session),
            None => ToggleOutcome::Busy,
        }
    }

    /// Comme `stop`, mais attend la fin d'un démarrage ou d'un arrêt en cours au lieu d'ignorer :
    /// une surveillance (disque plein, capture perdue) doit vraiment arrêter, sinon rien ne
    /// l'arrêterait.
    pub fn stop_when_free(&self) -> ToggleOutcome {
        let mut session = self.shared.lock_waiting();
        self.stop_if_recording(&mut session)
    }

    /// Arrête l'enregistrement en cours avant de quitter Wouzz, et garde la vidéo. Attend, au lieu
    /// d'ignorer : un démarrage ou un arrêt en cours se termine d'abord, rien ne se perd. Sans
    /// enregistrement en cours, ne fait rien.
    pub fn finish(&self) -> Result<(), SessionError> {
        let mut session = self.shared.lock_waiting();
        if !session.state().is_recording() {
            return Ok(());
        }
        session.stop().map(|_| ())
    }

    /// Comme `finish`, mais rend la main au bout de `limit` (`None`) : sur le fil principal à la
    /// sortie, un démarrage en cours peut attendre ce même fil pour créer ses fenêtres ; attendre
    /// son verrou sans limite bloquerait alors Wouzz pour toujours.
    pub fn finish_within(&self, limit: Duration) -> Option<Result<(), SessionError>> {
        let (sender, receiver) = mpsc::channel();
        let service = self.clone();
        thread::spawn(move || {
            let _ = sender.send(service.finish());
        });
        receiver.recv_timeout(limit).ok()
    }

    /// Surveille l'enregistrement en cours (disque et capture) ; `stop` l'arrête quand l'une des
    /// deux le demande. Attend un démarrage ou un arrêt en cours : hors du fil de l'interface.
    pub fn watch(&self, stop: StopAction) {
        let mut session = self.shared.lock_waiting();
        if !session.state().is_recording() {
            return;
        }
        let disk_stop = Arc::clone(&stop);
        session.watch_disk(Box::new(move || disk_stop()));
        session.watch_capture(self.start_capture_watch(stop));
        session.watch_voice(self.start_voice_watch());
    }

    /// Un micro qui disparaît ne coûte pas la vidéo : l'icône de la barre se barre et une
    /// notification le dit. Elle ne bloque pas l'enregistrement, qui continue sans voix.
    fn start_voice_watch(&self) -> CaptureWatch {
        let shared = self.shared.clone();
        let announced = self.shared.clone();
        let controls = Arc::clone(&self.controls);
        let notifier = Arc::clone(&self.notifier);
        CaptureWatch::start(
            self.capture_check_interval,
            move || shared.has_lost_voice(),
            move || {
                controls.set_voice(false);
                if let Some(kind) = announced.voice_loss_waiting() {
                    notifier.notify(voice_notice(kind));
                }
            },
        )
    }

    /// L'icône de haut-parleur de la barre suit le son du PC de la vidéo ; sans sortie son, une
    /// notification dit que la vidéo part sans lui.
    fn announce_system_sound(&self, state: SystemSoundState) {
        self.controls
            .set_system_sound(state == SystemSoundState::Recorded);
        if state == SystemSoundState::Unavailable {
            self.notifier.notify(Notice::SystemSoundUnavailable);
        }
    }

    fn start_capture_watch(&self, stop: StopAction) -> CaptureWatch {
        let shared = self.shared.clone();
        let notifier = Arc::clone(&self.notifier);
        CaptureWatch::start(
            self.capture_check_interval,
            move || shared.has_capture_ended(),
            move || {
                // Le message ne part que si la vidéo est bien gardée : il le promet.
                if stop() {
                    notifier.notify(Notice::CaptureStopped);
                }
            },
        )
    }

    fn stop_if_recording(&self, session: &mut RecordingSession) -> ToggleOutcome {
        if !session.state().is_recording() {
            return ToggleOutcome::Busy;
        }
        self.stop_session(session)
    }

    fn stop_session(&self, session: &mut RecordingSession) -> ToggleOutcome {
        // La barre disparaît tout de suite : l'arrêt de l'encodeur peut prendre une seconde ou deux.
        self.controls.close_windows();
        // La fenêtre de fin s'ouvre pendant que l'encodeur ferme le fichier : « Finalisation… ».
        let finish = session
            .video_in_progress()
            .and_then(|(video, screen)| self.controls.show_finish(video, screen));
        let result = session.stop();
        if let Some(id) = finish {
            self.controls.video_finalized(id, result.is_ok());
        }
        match result {
            Ok(_) => ToggleOutcome::Stopped,
            Err(error) => ToggleOutcome::Failed(error),
        }
    }

    fn start_session(
        &self,
        session: &mut RecordingSession,
        context: &StartContext,
    ) -> ToggleOutcome {
        match session.start(context, self.controls.as_ref()) {
            Ok(_) => {
                self.controls.show_bar();
                self.controls.set_voice(session.has_voice());
                self.announce_system_sound(session.system_sound());
                ToggleOutcome::Started
            }
            Err(error) => {
                self.controls.close_windows();
                ToggleOutcome::Failed(error)
            }
        }
    }
}

/// Le message qui dit pourquoi la voix manque : micro débranché en cours de route, ou voix
/// indisponible dès le départ (la vidéo part alors sans voix).
fn voice_notice(kind: VoiceLossKind) -> Notice {
    match kind {
        VoiceLossKind::Disappeared => Notice::MicrophoneLost,
        VoiceLossKind::Unavailable => Notice::VoiceUnavailable,
    }
}

/// Ce que Windows donne maintenant : dossier Vidéos, heure locale, et l'écran demandé ou, à défaut,
/// celui du curseur.
fn current_start_context(preferred: Option<ScreenTarget>) -> Result<StartContext, SessionError> {
    let Some(videos_root) = system_context::videos_folder() else {
        let missing = io::Error::new(io::ErrorKind::NotFound, "dossier Vidéos introuvable");
        return Err(SessionError::Folder(missing));
    };
    // L'écran se choisit ici, une seule fois : la capture, le compte à rebours et la barre le partagent.
    let screen = preferred
        .or_else(system_context::screen_under_cursor)
        .ok_or(SessionError::Recorder(RecorderError::Start))?;
    Ok(StartContext {
        videos_root,
        moment: system_context::local_moment(),
        screen,
    })
}
