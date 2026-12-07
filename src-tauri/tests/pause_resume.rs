// US-015 : « Reprendre » passe par un compte à rebours pendant lequel la prise reste en pause ;
// un second « Reprendre » n'y change rien, et « Arrêter » garde la vidéo jusqu'à la pause.
// Le service et la session sont les vrais ; l'enregistreur et les fenêtres sont des doublures.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use wouzz_lib::features::recording::LocalMoment;
use wouzz_lib::features::recording::{
    Notice, Notifier, Recorder, RecorderError, RecordingControls, RecordingService,
    RecordingSession, ScreenTarget, SessionError, SharedRecording, StartContext, ToggleOutcome,
};

type Log = Arc<Mutex<Vec<&'static str>>>;

struct LoggingRecorder {
    log: Log,
    file: Option<PathBuf>,
}

impl Recorder for LoggingRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.file = Some(file);
        Ok(())
    }
    fn stop(&mut self) -> Result<(), RecorderError> {
        self.log.lock().expect("journal").push("stop");
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"video").map_err(|_| RecorderError::Finish)
    }
    fn pause(&mut self) {
        self.log.lock().expect("journal").push("pause");
    }
    fn resume(&mut self) {
        self.log.lock().expect("journal").push("resume");
    }
}

/// Le compte à rebours de reprise dure tant que le test ne l'a pas libéré ; il prévient qu'il a commencé.
struct HeldCountdown {
    started: Mutex<Sender<()>>,
    release: Mutex<Receiver<()>>,
}

impl RecordingControls for HeldCountdown {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
    fn run_resume_countdown(&self, _screen: ScreenTarget) {
        self.started.lock().unwrap().send(()).unwrap();
        let _ = self.release.lock().unwrap().recv();
    }
}

struct SilentNotifier;

impl Notifier for SilentNotifier {
    fn notify(&self, _notice: Notice) {}
}

fn context(videos: &Path) -> Result<StartContext, SessionError> {
    Ok(StartContext {
        videos_root: videos.to_path_buf(),
        folder: Default::default(),
        moment: LocalMoment {
            year: 2026,
            month: 12,
            day: 7,
            hour: 9,
            minute: 6,
        },
        screen: ScreenTarget {
            handle: 1,
            left: 0,
            top: 0,
            width: 1920,
            height: 1080,
        },
    })
}

#[test]
fn stopping_during_the_resume_countdown_keeps_the_video_up_to_the_pause() {
    let videos = std::env::temp_dir().join(format!("wouzz-resume-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let log = Log::default();
    let recorder = LoggingRecorder {
        log: Arc::clone(&log),
        file: None,
    };
    let (started, countdown_started) = channel();
    let (release_countdown, release) = channel();
    let controls = HeldCountdown {
        started: Mutex::new(started),
        release: Mutex::new(release),
    };
    let shared = SharedRecording::from_session(RecordingSession::new(Box::new(recorder)));
    let service = RecordingService::new(shared, Arc::new(controls), Arc::new(SilentNotifier));
    assert!(matches!(
        service.toggle_with(|| context(&videos)),
        ToggleOutcome::Started
    ));
    assert!(matches!(service.pause(), ToggleOutcome::Paused));

    let resuming = service.clone();
    let first_resume = thread::spawn(move || resuming.resume_after_countdown());
    countdown_started.recv().expect("compte à rebours lancé");

    // Pendant le compte à rebours : toujours en pause, un second « Reprendre » est ignoré...
    assert!(service.is_paused());
    assert!(matches!(
        service.resume_after_countdown(),
        ToggleOutcome::Busy
    ));
    // ... et Ctrl + Maj + R arrête la prise.
    assert!(matches!(service.toggle(), ToggleOutcome::Stopped));
    release_countdown.send(()).unwrap();

    // La reprise arrivée après l'arrêt ne fait rien : l'enregistreur n'a jamais repris.
    assert!(matches!(first_resume.join().unwrap(), ToggleOutcome::Busy));
    assert_eq!(*log.lock().unwrap(), ["pause", "stop"]);
    let _ = fs::remove_dir_all(&videos);
}
