// Un enregistrement du début à la fin : réserve le fichier, lance l'enregistreur, suit l'état.
// Le compte à rebours s'intercale entre « prêt » et « en cours » : la capture ne démarre qu'après lui.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};

use super::disk_guard::{DiskGuard, DiskWatch};
use super::domain::recording_state::RecordingState;
use super::domain::video_naming::LocalMoment;
use super::infrastructure::screen_recorder::ScreenRecorder;
use super::infrastructure::{system_context, video_folder};
use super::{Recorder, RecorderError, RecordingControls, ScreenTarget};

/// Pourquoi un démarrage ou un arrêt n'a pas eu lieu.
#[derive(Debug)]
pub enum SessionError {
    /// Un enregistrement est déjà en cours (ou en train de s'arrêter).
    NotReady,
    /// Pas assez de place sur le disque : rien ne démarre (le créateur en est déjà prévenu).
    DiskFull,
    /// Aucun enregistrement en cours.
    NotRecording,
    /// Le dossier ou le fichier de la vidéo n'a pas pu être préparé.
    Folder(io::Error),
    Recorder(RecorderError),
}

/// Ce que Windows donne au moment de « Démarrer » : où ranger la vidéo, quand, et quel écran.
pub struct StartContext {
    pub videos_root: PathBuf,
    pub moment: LocalMoment,
    pub screen: ScreenTarget,
}

pub struct RecordingSession {
    recorder: Box<dyn Recorder>,
    state: RecordingState,
    file: Option<PathBuf>,
    disk_guard: Option<DiskGuard>,
    disk_watch: Option<DiskWatch>,
}

impl RecordingSession {
    pub fn new(recorder: Box<dyn Recorder>) -> Self {
        Self {
            recorder,
            state: RecordingState::Ready,
            file: None,
            disk_guard: None,
            disk_watch: None,
        }
    }

    /// Branche la surveillance de l'espace disque : refus au démarrage, arrêt en cours de route.
    pub fn with_disk_guard(mut self, guard: DiskGuard) -> Self {
        self.disk_guard = Some(guard);
        self
    }

    /// Surveille le disque de la vidéo en cours ; `on_full` arrête l'enregistrement. Sans effet
    /// hors enregistrement ou sans surveillance branchée.
    pub fn watch_disk(&mut self, on_full: Box<dyn FnOnce() + Send>) {
        if !self.state.is_recording() {
            return;
        }
        let folder = self.file.as_deref().and_then(Path::parent);
        if let (Some(guard), Some(folder)) = (&self.disk_guard, folder) {
            self.disk_watch = Some(guard.watch(folder.to_path_buf(), on_full));
        }
    }

    pub fn state(&self) -> RecordingState {
        self.state
    }

    /// Démarre un enregistrement de `screen` dans `<videos_root>\Wouzz\` après le compte à
    /// rebours, et renvoie le fichier de la vidéo.
    pub fn start(
        &mut self,
        videos_root: &Path,
        moment: LocalMoment,
        screen: ScreenTarget,
        controls: &dyn RecordingControls,
    ) -> Result<PathBuf, SessionError> {
        let counting = self
            .state
            .begin_countdown()
            .map_err(|_| SessionError::NotReady)?;
        // Avant le fichier et avant le compte à rebours : un disque plein ne laisse rien derrière lui.
        if let Some(guard) = &self.disk_guard {
            guard
                .check_start(&video_folder::wouzz_folder(videos_root))
                .map_err(|_| SessionError::DiskFull)?;
        }
        let file =
            video_folder::reserve_video_file(videos_root, moment).map_err(SessionError::Folder)?;
        self.state = counting;
        // Rien ne s'enregistre pendant le 3-2-1 : la vidéo commence après lui.
        controls.run_countdown(screen);
        let started = counting
            .begin_recording()
            .map_err(|_| SessionError::NotReady)
            .and_then(|recording| {
                self.recorder
                    .start(file.clone(), screen)
                    .map(|()| recording)
                    .map_err(SessionError::Recorder)
            });
        match started {
            Ok(recording) => {
                self.state = recording;
                self.file = Some(file.clone());
                Ok(file)
            }
            Err(error) => {
                // Rien n'a été enregistré : le fichier vide réservé ne doit pas rester dans le dossier.
                let _ = std::fs::remove_file(&file);
                self.state = self.state.cancel_start();
                Err(error)
            }
        }
    }

    /// Arrête l'enregistrement en cours et renvoie le fichier de la vidéo, lisible.
    pub fn stop(&mut self) -> Result<PathBuf, SessionError> {
        // Fin de la surveillance, quelle que soit la cause de l'arrêt (le fil ne tient pas ce verrou).
        self.disk_watch = None;
        let stopping = self
            .state
            .begin_stopping()
            .map_err(|_| SessionError::NotRecording)?;
        let result = self.recorder.stop();
        // Quoi qu'il arrive à l'arrêt, une nouvelle prise redevient possible.
        self.state = stopping.finish().unwrap_or(RecordingState::Ready);
        let file = self.file.take();
        match (result, file) {
            (Ok(()), Some(file)) => Ok(file),
            (Ok(()), None) => Err(SessionError::NotRecording),
            (Err(error), _) => Err(SessionError::Recorder(error)),
        }
    }
}

/// La session partagée entre le menu de l'icône et (plus tard) le raccourci et la barre.
#[derive(Clone)]
pub struct SharedRecording(Arc<Mutex<RecordingSession>>);

impl SharedRecording {
    /// Session branchée sur l'écran de Windows, avec la surveillance de l'espace disque.
    pub fn for_screen(disk_guard: DiskGuard) -> Self {
        let session = RecordingSession::new(Box::new(ScreenRecorder::new()));
        Self::from_session(session.with_disk_guard(disk_guard))
    }

    pub fn with_recorder(recorder: Box<dyn Recorder>) -> Self {
        Self::from_session(RecordingSession::new(recorder))
    }

    pub fn from_session(session: RecordingSession) -> Self {
        Self(Arc::new(Mutex::new(session)))
    }

    /// Lance la surveillance du disque si un enregistrement est en cours. Attend un démarrage ou
    /// un arrêt en cours : à appeler hors du fil de l'interface.
    pub fn watch_disk_space(&self, on_full: Box<dyn FnOnce() + Send>) {
        let mut session = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        session.watch_disk(on_full);
    }

    /// Un enregistrement est-il en cours ? (Faux aussi pendant un démarrage ou un arrêt.)
    pub fn is_recording(&self) -> bool {
        self.0
            .lock()
            .is_ok_and(|session| session.state().is_recording())
    }
}

/// Ce qu'a donné un « démarrer ou arrêter ».
#[derive(Debug)]
pub enum ToggleOutcome {
    Started,
    Stopped,
    /// Un démarrage ou un arrêt était déjà en cours : cet appui est ignoré.
    Busy,
    Failed(SessionError),
}

/// Démarre l'enregistrement s'il est prêt, l'arrête s'il est en cours. Peut durer plusieurs
/// secondes (compte à rebours, encodeur) : à appeler hors du fil de l'interface.
pub fn toggle_recording(
    shared: &SharedRecording,
    controls: &dyn RecordingControls,
) -> ToggleOutcome {
    toggle_recording_with(shared, controls, current_start_context)
}

/// Comme `toggle_recording`, avec le contexte du démarrage donné par l'appelant (lu seulement
/// quand un démarrage a lieu : l'écran est celui du curseur à cet instant).
pub fn toggle_recording_with(
    shared: &SharedRecording,
    controls: &dyn RecordingControls,
    context: impl FnOnce() -> Result<StartContext, SessionError>,
) -> ToggleOutcome {
    let mut session = match lock_session(shared) {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if session.state().is_recording() {
        return stop_session(&mut session, controls);
    }
    match context() {
        Ok(context) => start_session(&mut session, controls, &context),
        Err(error) => ToggleOutcome::Failed(error),
    }
}

/// Arrête l'enregistrement s'il est en cours ; ne démarre jamais. Sert la barre d'enregistrement :
/// un double clic sur « Arrêter » ne doit pas relancer une prise.
pub fn stop_recording(shared: &SharedRecording, controls: &dyn RecordingControls) -> ToggleOutcome {
    let mut session = match lock_session(shared) {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if !session.state().is_recording() {
        return ToggleOutcome::Busy;
    }
    stop_session(&mut session, controls)
}

/// Arrête l'enregistrement en cours avant de quitter Wouzz, et garde la vidéo. Attend, au lieu
/// d'ignorer : un démarrage ou un arrêt en cours se termine d'abord, rien ne se perd. Sans
/// enregistrement en cours, ne fait rien.
pub fn finish_recording(shared: &SharedRecording) -> Result<(), SessionError> {
    let mut session = shared.0.lock().unwrap_or_else(PoisonError::into_inner);
    if !session.state().is_recording() {
        return Ok(());
    }
    session.stop().map(|_| ())
}

/// Prend la session sans attendre : si un démarrage ou un arrêt est en cours, l'appui est ignoré.
fn lock_session(
    shared: &SharedRecording,
) -> Result<MutexGuard<'_, RecordingSession>, ToggleOutcome> {
    match shared.0.try_lock() {
        Ok(session) => Ok(session),
        Err(TryLockError::WouldBlock) => Err(ToggleOutcome::Busy),
        Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
    }
}

fn stop_session(session: &mut RecordingSession, controls: &dyn RecordingControls) -> ToggleOutcome {
    // La barre disparaît tout de suite : l'arrêt de l'encodeur peut prendre une seconde ou deux.
    controls.close_windows();
    match session.stop() {
        Ok(_) => ToggleOutcome::Stopped,
        Err(error) => ToggleOutcome::Failed(error),
    }
}

/// Ce que Windows donne maintenant : dossier Vidéos, heure locale, écran sous le curseur.
fn current_start_context() -> Result<StartContext, SessionError> {
    let Some(videos_root) = system_context::videos_folder() else {
        let missing = io::Error::new(io::ErrorKind::NotFound, "dossier Vidéos introuvable");
        return Err(SessionError::Folder(missing));
    };
    // L'écran se choisit ici, une seule fois : la capture, le compte à rebours et la barre le partagent.
    let screen = system_context::screen_under_cursor()
        .ok_or(SessionError::Recorder(RecorderError::Start))?;
    Ok(StartContext {
        videos_root,
        moment: system_context::local_moment(),
        screen,
    })
}

fn start_session(
    session: &mut RecordingSession,
    controls: &dyn RecordingControls,
    context: &StartContext,
) -> ToggleOutcome {
    match session.start(
        &context.videos_root,
        context.moment,
        context.screen,
        controls,
    ) {
        Ok(_) => {
            controls.show_bar();
            ToggleOutcome::Started
        }
        Err(error) => {
            controls.close_windows();
            ToggleOutcome::Failed(error)
        }
    }
}
