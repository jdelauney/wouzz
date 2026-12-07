// Cas : le son du PC de la vidéo qui démarre. Capté, la barre montre l'icône de haut-parleur ; sans
// sortie son, la vidéo part avec la voix seule et une notification le dit ; case décochée, la barre
// n'a rien à montrer et rien n'est dit. L'enregistreur et les fenêtres sont des doublures.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wouzz_lib::features::recording::{
    LocalMoment, Notice, Notifier, Recorder, RecorderError, RecordingControls, RecordingService,
    RecordingSession, ScreenTarget, SessionError, SharedRecording, StartContext, SystemSoundState,
    ToggleOutcome,
};

const WAIT: Duration = Duration::from_secs(2);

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
    day: 7,
    hour: 9,
    minute: 15,
};

struct SoundRecorder {
    state: SystemSoundState,
    file: Option<PathBuf>,
}

impl Recorder for SoundRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"video").map_err(|_| RecorderError::Finish)
    }

    fn system_sound(&self) -> SystemSoundState {
        self.state
    }
}

struct ChannelNotifier(Mutex<Sender<Notice>>);

impl Notifier for ChannelNotifier {
    fn notify(&self, notice: Notice) {
        let _ = self.0.lock().expect("canal").send(notice);
    }
}

/// Retient ce que la barre a su du son du PC.
#[derive(Default)]
struct BarSpy {
    system_sound_states: Mutex<Vec<bool>>,
}

impl RecordingControls for BarSpy {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
    fn set_system_sound(&self, is_recorded: bool) {
        self.system_sound_states
            .lock()
            .expect("états")
            .push(is_recorded);
    }
}

/// Démarre une vidéo dont le son du PC est `state` ; rend ce que la barre et les notifications ont reçu.
fn record_with(state: SystemSoundState, name: &str) -> (Vec<bool>, Receiver<Notice>) {
    let videos = std::env::temp_dir().join(format!("wouzz-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let recorder = SoundRecorder { state, file: None };
    let shared = SharedRecording::from_session(RecordingSession::new(Box::new(recorder)));
    let (sender, notices) = mpsc::channel();
    let bar = Arc::new(BarSpy::default());
    let service = RecordingService::new(
        shared,
        Arc::clone(&bar) as Arc<dyn RecordingControls>,
        Arc::new(ChannelNotifier(Mutex::new(sender))),
    );
    let started = service.toggle_with(|| context(&videos));
    assert!(matches!(started, ToggleOutcome::Started));
    assert!(matches!(service.stop(), ToggleOutcome::Stopped));
    let _ = fs::remove_dir_all(&videos);
    let states = bar.system_sound_states.lock().unwrap().clone();
    (states, notices)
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
fn recorded_system_sound_shows_the_speaker_and_says_nothing() {
    let (states, notices) = record_with(SystemSoundState::Recorded, "sound-recorded");
    assert_eq!(states, [true]);
    assert!(notices.recv_timeout(Duration::from_millis(200)).is_err());
}

#[test]
fn no_sound_output_keeps_the_video_and_says_so() {
    let (states, notices) = record_with(SystemSoundState::Unavailable, "sound-unavailable");
    assert_eq!(states, [false]);
    assert_eq!(
        notices.recv_timeout(WAIT).expect("notification"),
        Notice::SystemSoundUnavailable
    );
}

#[test]
fn unchecked_system_sound_shows_no_speaker_and_says_nothing() {
    let (states, notices) = record_with(SystemSoundState::Off, "sound-off");
    assert_eq!(states, [false]);
    assert!(notices.recv_timeout(Duration::from_millis(200)).is_err());
}
