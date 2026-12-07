// Cas : la voix n'a jamais pu démarrer (micro qui ne se rouvre pas après le compte à rebours, ou
// encodeur qui refuse la piste). L'enregistrement continue sans voix, la barre est barrée, et la
// notification dit que la voix est indisponible : pas « Micro débranché », qui serait inexact.
// L'enregistreur et les fenêtres sont des doublures ; la surveillance est la vraie.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wouzz_lib::features::recording::{
    LocalMoment, Notice, Notifier, Recorder, RecorderError, RecordingControls, RecordingService,
    RecordingSession, ScreenTarget, SessionError, SharedRecording, StartContext, ToggleOutcome,
    VoiceLossKind,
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

/// Enregistreur sans voix dès le départ : il écrit la vidéo à l'arrêt.
struct SilentRecorder {
    file: Option<PathBuf>,
}

impl Recorder for SilentRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"video finalisee").map_err(|_| RecorderError::Finish)
    }

    fn has_voice(&self) -> bool {
        false
    }

    fn voice_loss(&self) -> Option<VoiceLossKind> {
        Some(VoiceLossKind::Unavailable)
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
    let videos = std::env::temp_dir().join(format!("wouzz-voice-unavailable-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let recorder = SilentRecorder { file: None };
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
fn voice_unavailable_from_the_start_says_so_and_keeps_the_video() {
    let setup = setup();
    let started = setup.service.toggle_with(|| context(&setup.videos));
    assert!(matches!(started, ToggleOutcome::Started));
    setup.service.watch(Arc::new(|| true));

    let notice = setup.notices.recv_timeout(WAIT).expect("notification");
    assert_eq!(notice, Notice::VoiceUnavailable);
    // Une seule notification : pas de « Micro débranché » en plus.
    assert!(setup.notices.recv_timeout(QUIET).is_err());

    let stopped = setup.service.stop();
    assert!(matches!(stopped, ToggleOutcome::Stopped), "{stopped:?}");
    let video = setup.videos.join("Wouzz").join("2026-12-06 14-32.mp4");
    assert_eq!(fs::read(video).expect("vidéo gardée"), b"video finalisee");
    // La barre est barrée dès le départ, et le reste.
    let states = setup.bar.voice_states.lock().unwrap();
    assert!(!states.is_empty());
    assert!(states.iter().all(|&has_voice| !has_voice), "{states:?}");
    let _ = fs::remove_dir_all(&setup.videos);
}
