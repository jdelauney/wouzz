// US-005 (@integration) : le contrôle du micro avant le compte à rebours. L'enregistreur Windows, la
// sonde du micro et la fenêtre d'avertissement sont remplacés par des doublures ; le dossier
// « Vidéos » est un dossier temporaire.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use wouzz_lib::features::recording::{
    LocalMoment, MicChoice, MicStatus, MicrophoneGate, MicrophoneProbe, MicrophonePrompt, Notice,
    Notifier, Recorder, RecorderError, RecordingControls, RecordingService, ScreenTarget,
    SessionError, SharedRecording, StartContext, ToggleOutcome,
};

const DEC_6_14_32: LocalMoment = LocalMoment {
    year: 2026,
    month: 12,
    day: 6,
    hour: 14,
    minute: 32,
};

const SCREEN: ScreenTarget = ScreenTarget {
    handle: 1,
    left: 0,
    top: 0,
    width: 1920,
    height: 1080,
};

const WAIT: Duration = Duration::from_secs(5);

/// Ce que l'enregistreur doublé a vu : combien de démarrages, et si la voix était demandée.
#[derive(Default)]
struct RecorderLog {
    starts: AtomicU64,
    voice_requested: AtomicBool,
}

struct FakeRecorder {
    file: Option<PathBuf>,
    log: Arc<RecorderLog>,
}

impl Recorder for FakeRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.log.starts.fetch_add(1, Ordering::SeqCst);
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        self.file
            .take()
            .ok_or(RecorderError::NotRunning)
            .map(|_| ())
    }

    fn use_voice(&mut self, enabled: bool) {
        self.log.voice_requested.store(enabled, Ordering::SeqCst);
    }
}

struct NoControls;

impl RecordingControls for NoControls {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
}

struct SilentNotifier;

impl Notifier for SilentNotifier {
    fn notify(&self, _notice: Notice) {}
}

struct FakeProbe(MicStatus);

impl MicrophoneProbe for FakeProbe {
    fn check(&self) -> MicStatus {
        self.0
    }
}

/// Doublure de l'avertissement : rend la réponse donnée, après avoir prévenu le test qu'il est ouvert
/// et attendu qu'il le libère.
struct FakePrompt {
    answer: MicChoice,
    asked: Mutex<Sender<MicStatus>>,
    release: Mutex<Receiver<()>>,
    waits_for_release: bool,
    brought_to_front: AtomicU64,
}

impl MicrophonePrompt for FakePrompt {
    fn ask(&self, status: MicStatus) -> MicChoice {
        let _ = self.asked.lock().expect("canal").send(status);
        if self.waits_for_release {
            let _ = self.release.lock().expect("canal").recv_timeout(WAIT);
        }
        self.answer
    }

    fn bring_to_front(&self) {
        self.brought_to_front.fetch_add(1, Ordering::SeqCst);
    }
}

/// Dossier « Vidéos » temporaire, supprimé à la fin du test.
struct TempVideos(PathBuf);

impl TempVideos {
    fn new(test_name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("wouzz-{test_name}-{}", process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("dossier temporaire");
        Self(root)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// Fichiers laissés dans le dossier des vidéos.
    fn video_count(&self) -> usize {
        fs::read_dir(self.0.join("Wouzz")).map_or(0, |entries| entries.count())
    }
}

impl Drop for TempVideos {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Setup {
    service: RecordingService,
    prompt: Arc<FakePrompt>,
    log: Arc<RecorderLog>,
    asked: Receiver<MicStatus>,
    release: Sender<()>,
}

fn setup(status: MicStatus, answer: MicChoice, waits_for_release: bool) -> Setup {
    let log = Arc::new(RecorderLog::default());
    let recorder = FakeRecorder {
        file: None,
        log: Arc::clone(&log),
    };
    let (asked_tx, asked) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let prompt = Arc::new(FakePrompt {
        answer,
        asked: Mutex::new(asked_tx),
        release: Mutex::new(release_rx),
        waits_for_release,
        brought_to_front: AtomicU64::new(0),
    });
    let gate = MicrophoneGate::new(Arc::new(FakeProbe(status)), prompt.clone());
    let service = RecordingService::new(
        SharedRecording::with_recorder(Box::new(recorder)),
        Arc::new(NoControls),
        Arc::new(SilentNotifier),
    )
    .with_microphone_gate(Arc::new(gate));
    Setup {
        service,
        prompt,
        log,
        asked,
        release,
    }
}

fn start_context(videos: &Path) -> impl FnOnce() -> Result<StartContext, SessionError> {
    let videos_root = videos.to_path_buf();
    move || {
        Ok(StartContext {
            videos_root,
            folder: Default::default(),
            moment: DEC_6_14_32,
            screen: SCREEN,
        })
    }
}

// US-005-2 – Aucun micro branché, « Annuler » : rien ne démarre et aucune vidéo n'est créée
#[test]
fn cancelling_the_warning_starts_nothing_and_creates_no_file() {
    let videos = TempVideos::new("mic-cancel");
    let setup = setup(MicStatus::NoMicrophone, MicChoice::Cancel, false);

    let outcome = setup.service.toggle_with(start_context(videos.path()));

    assert!(matches!(outcome, ToggleOutcome::Cancelled));
    assert_eq!(setup.asked.try_recv(), Ok(MicStatus::NoMicrophone));
    assert_eq!(setup.log.starts.load(Ordering::SeqCst), 0);
    assert_eq!(videos.video_count(), 0);
    assert!(!setup.service.is_recording());
}

// US-005-2 – Aucun micro branché : « Enregistrer sans voix » démarre une vidéo sans voix
#[test]
fn recording_without_voice_starts_a_video_without_voice() {
    let videos = TempVideos::new("mic-without-voice");
    let setup = setup(
        MicStatus::NoMicrophone,
        MicChoice::RecordWithoutVoice,
        false,
    );

    let outcome = setup.service.toggle_with(start_context(videos.path()));

    assert!(matches!(outcome, ToggleOutcome::Started));
    assert!(!setup.log.voice_requested.load(Ordering::SeqCst));
    assert_eq!(videos.video_count(), 1);
}

// US-005-3 – Accès refusé par Windows : même choix, avec l'état « accès refusé » transmis à la fenêtre
#[test]
fn access_denied_is_reported_to_the_warning() {
    let videos = TempVideos::new("mic-denied");
    let setup = setup(MicStatus::AccessDenied, MicChoice::Cancel, false);

    setup.service.toggle_with(start_context(videos.path()));

    assert_eq!(setup.asked.try_recv(), Ok(MicStatus::AccessDenied));
}

// Micro disponible : aucun avertissement, la voix est enregistrée
#[test]
fn an_available_microphone_starts_with_voice_and_no_warning() {
    let videos = TempVideos::new("mic-available");
    let setup = setup(MicStatus::Available, MicChoice::Cancel, false);

    let outcome = setup.service.toggle_with(start_context(videos.path()));

    assert!(matches!(outcome, ToggleOutcome::Started));
    assert!(setup.log.voice_requested.load(Ordering::SeqCst));
    assert!(setup.asked.try_recv().is_err());
}

// Pendant l'avertissement : le verrou de la session est libre, un second « Démarrer » est ignoré
// et ramène la fenêtre au premier plan.
#[test]
fn the_session_is_free_while_the_warning_waits() {
    let videos = TempVideos::new("mic-waiting");
    let setup = setup(MicStatus::NoMicrophone, MicChoice::Cancel, true);
    let service = setup.service.clone();
    let root = videos.path().to_path_buf();
    let first = thread::spawn(move || service.toggle_with(start_context(&root)));
    setup
        .asked
        .recv_timeout(WAIT)
        .expect("avertissement ouvert");

    let quit = setup.service.finish_within(Duration::from_secs(1));
    let second = setup.service.toggle_with(start_context(videos.path()));
    setup.release.send(()).expect("libération");

    assert!(matches!(quit, Some(Ok(()))), "le verrou était tenu");
    assert!(matches!(second, ToggleOutcome::Busy));
    assert_eq!(setup.prompt.brought_to_front.load(Ordering::SeqCst), 1);
    assert!(matches!(
        first.join().expect("fil"),
        ToggleOutcome::Cancelled
    ));
}
