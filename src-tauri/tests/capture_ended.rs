// Cas limite du plan (sans scénario dans la spec) : une capture qui s'arrête seule (écran débranché,
// écriture refusée). L'enregistreur Windows est remplacé par une doublure qui signale sa fin ; la
// vidéo doit être gardée, les fenêtres fermées, et le créateur prévenu.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wouzz_lib::features::recording::{
    LocalMoment, Notice, Notifier, Recorder, RecorderError, RecordingControls, RecordingService,
    RecordingSession, ScreenTarget, SessionError, SharedRecording, StartContext, ToggleOutcome,
};

const WAIT: Duration = Duration::from_secs(10);

const SCREEN: ScreenTarget = ScreenTarget {
    handle: 1,
    left: 0,
    top: 0,
    width: 1920,
    height: 1080,
};

const DEC_6_14_32: LocalMoment = LocalMoment {
    year: 2026,
    month: 12,
    day: 6,
    hour: 14,
    minute: 32,
};

/// Enregistreur doublé : `ended` passe à vrai quand le test « débranche l'écran ».
struct FakeRecorder {
    file: Option<PathBuf>,
    ended: Arc<AtomicBool>,
}

impl Recorder for FakeRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"video gardee").map_err(|_| RecorderError::Finish)
    }

    fn has_ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }
}

struct FakeNotifier(Mutex<mpsc::Sender<Notice>>);

impl Notifier for FakeNotifier {
    fn notify(&self, notice: Notice) {
        let _ = self.0.lock().expect("canal des notifications").send(notice);
    }
}

/// Fenêtres doublées : compte les fermetures.
#[derive(Default)]
struct CountingControls {
    closed: AtomicU64,
}

impl RecordingControls for CountingControls {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {
        self.closed.fetch_add(1, Ordering::SeqCst);
    }
}

struct Setup {
    service: RecordingService,
    controls: Arc<CountingControls>,
    ended: Arc<AtomicBool>,
    notices: Receiver<Notice>,
    videos: PathBuf,
}

fn setup() -> Setup {
    let videos = std::env::temp_dir().join(format!("wouzz-capture-ended-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let ended = Arc::new(AtomicBool::new(false));
    let recorder = FakeRecorder {
        file: None,
        ended: Arc::clone(&ended),
    };
    let shared = SharedRecording::from_session(RecordingSession::new(Box::new(recorder)));
    let (sender, notices) = mpsc::channel();
    let controls = Arc::new(CountingControls::default());
    let service = RecordingService::new(
        shared,
        Arc::clone(&controls) as Arc<dyn RecordingControls>,
        Arc::new(FakeNotifier(Mutex::new(sender))),
    )
    .with_capture_check_interval(Duration::from_millis(1));
    Setup {
        service,
        controls,
        ended,
        notices,
        videos,
    }
}

fn context(videos: &Path) -> Result<StartContext, SessionError> {
    Ok(StartContext {
        videos_root: videos.to_path_buf(),
        folder: Default::default(),
        moment: DEC_6_14_32,
        screen: SCREEN,
    })
}

#[test]
fn capture_ending_alone_stops_like_stop_keeps_the_video_and_warns() {
    let setup = setup();
    let started = setup.service.toggle_with(|| context(&setup.videos));
    assert!(matches!(started, ToggleOutcome::Started));
    let stopper = setup.service.clone();
    setup.service.watch(Arc::new(move || {
        matches!(stopper.stop_when_free(), ToggleOutcome::Stopped)
    }));
    let closed_before = setup.controls.closed.load(Ordering::SeqCst);

    setup.ended.store(true, Ordering::SeqCst);

    let notice = setup.notices.recv_timeout(WAIT).expect("message");
    assert_eq!(notice, Notice::CaptureStopped);
    assert!(!setup.service.is_recording());
    assert!(setup.controls.closed.load(Ordering::SeqCst) > closed_before);
    let video = setup.videos.join("Wouzz").join("2026-12-06 14-32.mp4");
    assert_eq!(fs::read(video).expect("vidéo gardée"), b"video gardee");
    let _ = fs::remove_dir_all(&setup.videos);
}
