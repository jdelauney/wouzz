// Cas : le micro choisi dans le panneau est introuvable au démarrage (débranché, identifiant changé).
// La voix est enregistrée avec le micro par défaut de Windows : la barre garde la voix, la vidéo est
// gardée, et UNE notification dit quel micro manquait, sans code d'erreur. L'enregistreur et les
// fenêtres sont des doublures ; le service est le vrai.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wouzz_lib::features::recording::{
    LocalMoment, Notice, Notifier, Recorder, RecorderError, RecordingControls, RecordingService,
    RecordingSession, ScreenTarget, SessionError, SharedRecording, StartContext, ToggleOutcome,
};

const WAIT: Duration = Duration::from_secs(10);
/// Délai pendant lequel aucune autre notification ne doit arriver.
const QUIET: Duration = Duration::from_millis(300);

const SCREEN: ScreenTarget = ScreenTarget {
    handle: 1,
    left: 0,
    top: 0,
    width: 1920,
    height: 1080,
};

const MOMENT: LocalMoment = LocalMoment {
    year: 2026,
    month: 12,
    day: 6,
    hour: 14,
    minute: 32,
};

/// Enregistreur dont le micro choisi manque : la voix du micro par défaut le remplace.
struct FallbackRecorder {
    file: Option<PathBuf>,
}

impl Recorder for FallbackRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"video finalisee").map_err(|_| RecorderError::Finish)
    }

    fn missing_microphone(&self) -> Option<String> {
        Some("Rode NT-USB".to_string())
    }
}

struct ChannelNotifier(Mutex<Sender<Notice>>);

impl Notifier for ChannelNotifier {
    fn notify(&self, notice: Notice) {
        let _ = self.0.lock().expect("canal").send(notice);
    }
}

/// Retient ce que la barre a su de la voix, à chaque fois.
#[derive(Default)]
struct BarSpy {
    voice_states: Mutex<Vec<bool>>,
}

impl RecordingControls for BarSpy {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
    fn set_voice(&self, has_voice: bool) {
        self.voice_states.lock().expect("états").push(has_voice);
    }
}

struct Setup {
    service: RecordingService,
    bar: Arc<BarSpy>,
    notices: Receiver<Notice>,
    videos: PathBuf,
}

fn setup() -> Setup {
    let videos = std::env::temp_dir().join(format!("wouzz-microphone-missing-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let recorder = FallbackRecorder { file: None };
    let shared = SharedRecording::from_session(RecordingSession::new(Box::new(recorder)));
    let (sender, notices) = mpsc::channel();
    let bar = Arc::new(BarSpy::default());
    let service = RecordingService::new(
        shared,
        Arc::clone(&bar) as Arc<dyn RecordingControls>,
        Arc::new(ChannelNotifier(Mutex::new(sender))),
    )
    .with_capture_check_interval(Duration::from_millis(1));
    Setup {
        service,
        bar,
        notices,
        videos,
    }
}

fn context(videos: &Path) -> Result<StartContext, SessionError> {
    Ok(StartContext {
        videos_root: videos.to_path_buf(),
        folder: Default::default(),
        moment: MOMENT,
        screen: SCREEN,
    })
}

#[test]
fn missing_chosen_microphone_is_announced_and_the_voice_goes_on() {
    let setup = setup();
    let started = setup.service.toggle_with(|| context(&setup.videos));
    assert!(matches!(started, ToggleOutcome::Started));
    setup.service.watch(Arc::new(|| true));

    let notice = setup.notices.recv_timeout(WAIT).expect("notification");
    assert_eq!(
        notice,
        Notice::ChosenMicrophoneMissing {
            name: "Rode NT-USB".to_string()
        }
    );
    let text = notice.body();
    assert!(text.starts_with("« Rode NT-USB » est introuvable"));
    assert!(text.contains("micro par défaut de Windows"));
    // Une seule notification : ni « Enregistrement sans voix » ni « Micro débranché ».
    assert!(setup.notices.recv_timeout(QUIET).is_err());

    let stopped = setup.service.stop();
    assert!(matches!(stopped, ToggleOutcome::Stopped), "{stopped:?}");
    let video = setup.videos.join("Wouzz").join("2026-12-06 14-32.mp4");
    assert_eq!(fs::read(video).expect("vidéo gardée"), b"video finalisee");
    // La voix reste dans la vidéo : la barre n'est jamais barrée.
    let states = setup.bar.voice_states.lock().unwrap();
    assert!(!states.is_empty());
    assert!(states.iter().all(|&has_voice| has_voice), "{states:?}");
    let _ = fs::remove_dir_all(&setup.videos);
}
