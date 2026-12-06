// Un enregistrement du début à la fin : réserve le fichier, lance l'enregistreur, suit l'état.
// Le compte à rebours (avec la barre d'enregistrement) viendra s'intercaler entre « prêt » et
// « en cours » ; pour l'instant l'enregistrement démarre aussitôt.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, TryLockError};

use super::domain::recording_state::RecordingState;
use super::domain::video_naming::LocalMoment;
use super::infrastructure::screen_recorder::ScreenRecorder;
use super::infrastructure::{system_context, video_folder};
use super::{Recorder, RecorderError};

/// Pourquoi un démarrage ou un arrêt n'a pas eu lieu.
#[derive(Debug)]
pub enum SessionError {
    /// Un enregistrement est déjà en cours (ou en train de s'arrêter).
    NotReady,
    /// Aucun enregistrement en cours.
    NotRecording,
    /// Le dossier ou le fichier de la vidéo n'a pas pu être préparé.
    Folder(io::Error),
    Recorder(RecorderError),
}

pub struct RecordingSession {
    recorder: Box<dyn Recorder>,
    state: RecordingState,
    file: Option<PathBuf>,
}

impl RecordingSession {
    pub fn new(recorder: Box<dyn Recorder>) -> Self {
        Self {
            recorder,
            state: RecordingState::Ready,
            file: None,
        }
    }

    pub fn state(&self) -> RecordingState {
        self.state
    }

    /// Démarre un enregistrement dans `<videos_root>\Wouzz\` et renvoie le fichier de la vidéo.
    pub fn start(
        &mut self,
        videos_root: &Path,
        moment: LocalMoment,
    ) -> Result<PathBuf, SessionError> {
        let counting = self
            .state
            .begin_countdown()
            .map_err(|_| SessionError::NotReady)?;
        let file =
            video_folder::reserve_video_file(videos_root, moment).map_err(SessionError::Folder)?;
        // Pas encore de compte à rebours : on passe directement à « en cours ».
        let recording = counting
            .begin_recording()
            .map_err(|_| SessionError::NotReady)?;
        if let Err(error) = self.recorder.start(file.clone()) {
            // Rien n'a été enregistré : le fichier vide réservé ne doit pas rester dans le dossier.
            let _ = std::fs::remove_file(&file);
            return Err(SessionError::Recorder(error));
        }
        self.state = recording;
        self.file = Some(file.clone());
        Ok(file)
    }

    /// Arrête l'enregistrement en cours et renvoie le fichier de la vidéo, lisible.
    pub fn stop(&mut self) -> Result<PathBuf, SessionError> {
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
    /// Session branchée sur l'écran de Windows.
    pub fn for_screen() -> Self {
        Self::with_recorder(Box::new(ScreenRecorder::new()))
    }

    pub fn with_recorder(recorder: Box<dyn Recorder>) -> Self {
        Self(Arc::new(Mutex::new(RecordingSession::new(recorder))))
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

/// Démarre l'enregistrement s'il est prêt, l'arrête s'il est en cours. Peut durer une ou deux
/// secondes (encodeur) : à appeler hors du fil de l'interface.
pub fn toggle_recording(shared: &SharedRecording) -> ToggleOutcome {
    let mut session = match shared.0.try_lock() {
        Ok(session) => session,
        Err(TryLockError::WouldBlock) => return ToggleOutcome::Busy,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
    };
    if session.state().is_recording() {
        return match session.stop() {
            Ok(_) => ToggleOutcome::Stopped,
            Err(error) => ToggleOutcome::Failed(error),
        };
    }
    let Some(videos) = system_context::videos_folder() else {
        let missing = io::Error::new(io::ErrorKind::NotFound, "dossier Vidéos introuvable");
        return ToggleOutcome::Failed(SessionError::Folder(missing));
    };
    match session.start(&videos, system_context::local_moment()) {
        Ok(_) => ToggleOutcome::Started,
        Err(error) => ToggleOutcome::Failed(error),
    }
}
