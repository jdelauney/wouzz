// Un enregistrement du début à la fin : réserve le fichier, lance l'enregistreur, suit l'état.
// Le compte à rebours s'intercale entre « prêt » et « en cours » : la capture ne démarre qu'après lui.
// Le partage de la session entre le menu, le raccourci et la barre est dans `shared_recording.rs`,
// les cas d'usage (démarrer, arrêter, quitter) dans `recording_service.rs`.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::capture_watch::CaptureWatch;
use super::disk_guard::{DiskGuard, DiskWatch, OnFull};
use super::domain::finished_video::FinishedVideo;
use super::domain::recorded_time::RecordedTime;
use super::domain::recording_state::RecordingState;
use super::domain::video_naming::LocalMoment;
use super::infrastructure::video_folder::{self, FolderChoice};
use super::{
    Recorder, RecorderError, RecordingControls, ScreenTarget, SystemSoundState, VoiceLossKind,
};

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
    /// Le dossier choisi dans les Réglages, ou le dossier habituel `<videos_root>\Wouzz`.
    pub folder: FolderChoice,
    pub moment: LocalMoment,
    pub screen: ScreenTarget,
}

pub struct RecordingSession {
    recorder: Box<dyn Recorder>,
    state: RecordingState,
    file: Option<PathBuf>,
    /// Le temps enregistré (pauses retirées) et l'écran : la durée de la vidéo et sa fenêtre de fin.
    capture: Option<(RecordedTime, ScreenTarget)>,
    disk_guard: Option<DiskGuard>,
    disk_watch: Option<DiskWatch>,
    capture_watch: Option<CaptureWatch>,
    voice_watch: Option<CaptureWatch>,
    /// La prochaine vidéo (ou celle en cours) porte-t-elle la voix ? Non après « Enregistrer sans voix ».
    has_voice: bool,
}

impl RecordingSession {
    pub fn new(recorder: Box<dyn Recorder>) -> Self {
        Self {
            recorder,
            state: RecordingState::Ready,
            file: None,
            capture: None,
            disk_guard: None,
            disk_watch: None,
            capture_watch: None,
            voice_watch: None,
            has_voice: true,
        }
    }

    /// Branche la surveillance de l'espace disque : refus au démarrage, arrêt en cours de route.
    pub fn with_disk_guard(mut self, guard: DiskGuard) -> Self {
        self.disk_guard = Some(guard);
        self
    }

    /// Surveille le disque de la vidéo en cours ; `on_full` arrête l'enregistrement et dit si la
    /// vidéo a bien été finalisée. Sans effet hors enregistrement ou sans surveillance branchée.
    pub fn watch_disk(&mut self, on_full: OnFull) {
        if !self.state.is_recording() {
            return;
        }
        let folder = self.file.as_deref().and_then(Path::parent);
        if let (Some(guard), Some(folder)) = (&self.disk_guard, folder) {
            self.disk_watch = Some(guard.watch(folder.to_path_buf(), on_full));
        }
    }

    /// Garde la surveillance de la capture le temps de l'enregistrement en cours.
    pub fn watch_capture(&mut self, watch: CaptureWatch) {
        if self.state.is_recording() {
            self.capture_watch = Some(watch);
        }
    }

    /// Garde la surveillance du micro le temps de l'enregistrement en cours.
    pub fn watch_voice(&mut self, watch: CaptureWatch) {
        if self.state.is_recording() {
            self.voice_watch = Some(watch);
        }
    }

    /// Décide, avant le démarrage, si la vidéo portera la voix du micro.
    pub fn choose_voice(&mut self, has_voice: bool) {
        self.has_voice = has_voice;
    }

    /// La vidéo porte-t-elle la voix ? Sert le voyant du micro de la barre. En cours
    /// d'enregistrement, l'enregistreur a le dernier mot : le micro peut avoir disparu.
    pub fn has_voice(&self) -> bool {
        self.has_voice && !self.has_lost_voice()
    }

    /// Pourquoi la voix voulue ne va pas à la vidéo : le micro a disparu, ou il n'a jamais pu démarrer.
    pub fn voice_loss(&self) -> Option<VoiceLossKind> {
        if self.state.is_recording() && self.has_voice {
            self.recorder.voice_loss()
        } else {
            None
        }
    }

    /// Le créateur voulait la voix, et le micro est absent ou a disparu depuis le départ.
    pub fn has_lost_voice(&self) -> bool {
        self.voice_loss().is_some()
    }

    /// Le micro choisi manquait au démarrage de la vidéo en cours : son nom, pour le dire au créateur.
    pub fn missing_microphone(&self) -> Option<String> {
        if self.state.is_recording() && self.has_voice {
            self.recorder.missing_microphone()
        } else {
            None
        }
    }

    /// Ce que la vidéo en cours fait du son du PC (rien hors enregistrement).
    pub fn system_sound(&self) -> SystemSoundState {
        if self.state.is_recording() {
            self.recorder.system_sound()
        } else {
            SystemSoundState::Off
        }
    }

    pub fn state(&self) -> RecordingState {
        self.state
    }

    /// La capture s'est-elle arrêtée seule (écran débranché, écriture refusée) ?
    pub fn has_capture_ended(&self) -> bool {
        self.state.is_recording() && self.recorder.has_ended()
    }

    /// Démarre un enregistrement de l'écran du contexte dans le dossier des vidéos (`<videos_root>\Wouzz\` ou le dossier choisi) après le
    /// compte à rebours, et renvoie le fichier de la vidéo.
    pub fn start(
        &mut self,
        context: &StartContext,
        controls: &dyn RecordingControls,
    ) -> Result<PathBuf, SessionError> {
        let counting = self
            .state
            .begin_countdown()
            .map_err(|_| SessionError::NotReady)?;
        // Avant le fichier et avant le compte à rebours : un disque plein ne laisse rien derrière lui.
        let folder = context.folder.target(&context.videos_root);
        self.check_disk_room(&folder)?;
        let file = video_folder::reserve_video_file(&folder, context.moment)
            .map_err(SessionError::Folder)?;
        self.state = counting;
        // Rien ne s'enregistre pendant le 3-2-1 : la vidéo commence après lui.
        controls.run_countdown(context.screen);
        match self.begin_capture(&file, context.screen) {
            Ok(recording) => {
                self.state = recording;
                self.file = Some(file.clone());
                self.capture = Some((RecordedTime::start(Instant::now()), context.screen));
                Ok(file)
            }
            Err(error) => {
                self.abandon_start(&file);
                Err(error)
            }
        }
    }

    /// La vidéo en cours, telle qu'elle sera à l'arrêt (durée mesurée maintenant), avec l'écran
    /// enregistré ; `None` hors enregistrement. À lire juste avant `stop`.
    pub fn video_in_progress(&self) -> Option<(FinishedVideo, ScreenTarget)> {
        let screen = self.capture.as_ref()?.1;
        let file = self.file.clone()?;
        Some((FinishedVideo::finalizing(file, self.recorded()?), screen))
    }

    /// Durée enregistrée, pauses non comptées ; figée pendant la pause. `None` hors enregistrement.
    pub fn recorded(&self) -> Option<Duration> {
        let (time, _) = self.capture.as_ref()?;
        Some(time.elapsed(Instant::now()))
    }

    /// L'écran de la prise en cours (celui du compte à rebours de reprise) ; `None` hors enregistrement.
    pub fn screen(&self) -> Option<ScreenTarget> {
        self.capture.as_ref().map(|(_, screen)| *screen)
    }

    /// Met l'enregistrement en pause : rien de ce qui suit n'entre dans la vidéo.
    pub fn pause(&mut self) -> Result<(), SessionError> {
        let paused = self.state.pause().map_err(|_| SessionError::NotRecording)?;
        self.recorder.pause();
        if let Some((time, _)) = self.capture.as_mut() {
            time.pause(Instant::now());
        }
        self.state = paused;
        Ok(())
    }

    /// Reprend l'enregistrement en pause : la vidéo repart là où elle s'était arrêtée.
    pub fn resume(&mut self) -> Result<(), SessionError> {
        let recording = self
            .state
            .resume()
            .map_err(|_| SessionError::NotRecording)?;
        self.recorder.resume();
        if let Some((time, _)) = self.capture.as_mut() {
            time.resume(Instant::now());
        }
        self.state = recording;
        Ok(())
    }

    /// Arrête l'enregistrement en cours et renvoie le fichier de la vidéo, lisible.
    pub fn stop(&mut self) -> Result<PathBuf, SessionError> {
        // Fin des surveillances, quelle que soit la cause de l'arrêt (leurs fils ne tiennent pas ce verrou).
        self.disk_watch = None;
        self.capture_watch = None;
        self.voice_watch = None;
        let stopping = self
            .state
            .begin_stopping()
            .map_err(|_| SessionError::NotRecording)?;
        let result = self.recorder.stop();
        // Quoi qu'il arrive à l'arrêt, une nouvelle prise redevient possible.
        self.state = stopping.finish().unwrap_or(RecordingState::Ready);
        let file = self.file.take();
        self.capture = None;
        match (result, file) {
            (Ok(()), Some(file)) => Ok(file),
            (Ok(()), None) => Err(SessionError::NotRecording),
            (Err(error), _) => Err(SessionError::Recorder(error)),
        }
    }

    fn check_disk_room(&self, folder: &Path) -> Result<(), SessionError> {
        match &self.disk_guard {
            Some(guard) => guard
                .check_start(folder)
                .map_err(|_| SessionError::DiskFull),
            None => Ok(()),
        }
    }

    /// Lance la capture une fois le compte à rebours fini ; renvoie le nouvel état.
    fn begin_capture(
        &mut self,
        file: &Path,
        screen: ScreenTarget,
    ) -> Result<RecordingState, SessionError> {
        let recording = self
            .state
            .begin_recording()
            .map_err(|_| SessionError::NotReady)?;
        self.recorder.use_voice(self.has_voice);
        self.recorder
            .start(file.to_path_buf(), screen)
            .map_err(SessionError::Recorder)?;
        Ok(recording)
    }

    /// Rien n'a été enregistré : le fichier vide réservé ne doit pas rester dans le dossier.
    fn abandon_start(&mut self, file: &Path) {
        let _ = std::fs::remove_file(file);
        self.state = self.state.cancel_start();
    }
}
