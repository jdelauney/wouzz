// US-015 : « Arrêter » pendant la pause garde la vidéo jusqu'à l'instant de la pause. Le service et la
// session sont les vrais ; l'enregistreur, les fenêtres et le notificateur sont des doublures.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use wouzz_lib::features::recording::{
    FinishedVideo, LocalMoment, Notice, Notifier, Recorder, RecorderError, RecordingControls,
    RecordingService, RecordingSession, ScreenTarget, SessionError, SharedRecording, StartContext,
    ToggleOutcome,
};

/// Ce que l'enregistreur doublé a vécu, dans l'ordre.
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
        fs::write(file, b"video finalisee").map_err(|_| RecorderError::Finish)
    }

    fn pause(&mut self) {
        self.log.lock().expect("journal").push("pause");
    }

    fn resume(&mut self) {
        self.log.lock().expect("journal").push("resume");
    }
}

/// Fenêtres doublées : retient ce que la barre a su de la pause, et la vidéo de la fenêtre de fin.
#[derive(Default)]
struct BarSpy {
    pauses: Mutex<Vec<(bool, Duration)>>,
    finished: Mutex<Option<FinishedVideo>>,
}

impl RecordingControls for BarSpy {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
    fn set_pause(&self, is_paused: bool, recorded: Duration) {
        self.pauses
            .lock()
            .expect("pauses")
            .push((is_paused, recorded));
    }
    fn show_finish(&self, video: FinishedVideo, _screen: ScreenTarget) -> Option<u32> {
        *self.finished.lock().expect("fin") = Some(video);
        Some(1)
    }
}

struct SilentNotifier;

impl Notifier for SilentNotifier {
    fn notify(&self, _notice: Notice) {}
}

const SCREEN: ScreenTarget = ScreenTarget {
    handle: 1,
    left: 0,
    top: 0,
    width: 1920,
    height: 1080,
};

fn context(videos: &Path) -> Result<StartContext, SessionError> {
    Ok(StartContext {
        videos_root: videos.to_path_buf(),
        folder: Default::default(),
        moment: LocalMoment {
            year: 2026,
            month: 12,
            day: 7,
            hour: 9,
            minute: 5,
        },
        screen: SCREEN,
    })
}

#[test]
fn stopping_from_a_pause_keeps_the_video_up_to_the_pause() {
    let videos = std::env::temp_dir().join(format!("wouzz-pause-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let log = Log::default();
    let recorder = LoggingRecorder {
        log: Arc::clone(&log),
        file: None,
    };
    let shared = SharedRecording::from_session(RecordingSession::new(Box::new(recorder)));
    let bar = Arc::new(BarSpy::default());
    let service = RecordingService::new(
        shared,
        Arc::clone(&bar) as Arc<dyn RecordingControls>,
        Arc::new(SilentNotifier),
    );
    assert!(matches!(
        service.toggle_with(|| context(&videos)),
        ToggleOutcome::Started
    ));

    thread::sleep(Duration::from_millis(200));
    assert!(matches!(service.pause(), ToggleOutcome::Paused));
    // Un second clic rapide sur « Pause » est ignoré : une seule pause.
    assert!(matches!(service.pause(), ToggleOutcome::Busy));
    thread::sleep(Duration::from_millis(800));
    assert!(matches!(service.stop(), ToggleOutcome::Stopped));

    // L'enregistreur n'a vu qu'une pause, puis l'arrêt (sans reprise) ; le fichier est clos.
    assert_eq!(*log.lock().unwrap(), ["pause", "stop"]);
    let video = videos.join("Wouzz").join("2026-12-07 09-05.mp4");
    assert_eq!(fs::read(video).expect("vidéo gardée"), b"video finalisee");
    // La barre a su la pause à la durée enregistrée avant elle, pas à celle d'après.
    let pauses = bar.pauses.lock().unwrap();
    assert_eq!(pauses.len(), 1);
    assert!(pauses[0].0 && pauses[0].1 >= Duration::from_millis(150));
    assert!(pauses[0].1 < Duration::from_millis(500));
    // La fenêtre de fin annonce la durée hors pause (0 s), pas 1 s.
    let finished = bar.finished.lock().unwrap();
    assert_eq!(
        finished.as_ref().expect("fenêtre de fin").duration_text(),
        "0 s"
    );
    let _ = fs::remove_dir_all(&videos);
}
