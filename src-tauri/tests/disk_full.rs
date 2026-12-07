// US-004 (@integration) : le disque plein. L'espace libre, l'enregistreur Windows et les
// notifications sont remplacés par des doublures ; « 3 minutes » = 180 mesures espacées d'une
// milliseconde, pour ne pas attendre.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wouzz_lib::features::recording::{
    DiskGuard, DiskLimits, DiskSpace, LocalMoment, Notice, Notifier, Recorder, RecorderError,
    RecordingControls, RecordingService, RecordingSession, ScreenTarget, SessionError,
    SharedRecording, StartContext, ToggleOutcome,
};

const MEGABYTE: u64 = 1024 * 1024;
const PLENTY: u64 = 50 * 1024 * MEGABYTE;
const ALMOST_FULL: u64 = 400 * MEGABYTE;
/// Un enregistrement de 3 minutes, mesuré chaque seconde.
const THREE_MINUTES_OF_CHECKS: u64 = 180;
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

/// Disque doublé : assez de place pour `rooms` mesures, puis presque plus rien. Compte les
/// secondes « enregistrées » pour que la fausse vidéo sache combien de temps elle a duré.
struct FakeDisk {
    rooms: u64,
    checks: AtomicU64,
    seconds_recorded: Arc<AtomicU64>,
}

impl DiskSpace for FakeDisk {
    fn free_bytes(&self, _folder: &Path) -> Option<u64> {
        let check = self.checks.fetch_add(1, Ordering::SeqCst);
        if check < self.rooms {
            self.seconds_recorded.fetch_add(1, Ordering::SeqCst);
            Some(PLENTY)
        } else {
            Some(ALMOST_FULL)
        }
    }
}

/// Enregistreur doublé : à l'arrêt, le fichier dit combien de secondes ont été enregistrées.
struct FakeRecorder {
    file: Option<PathBuf>,
    seconds_recorded: Arc<AtomicU64>,
    started: Arc<AtomicU64>,
}

impl Recorder for FakeRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.started.fetch_add(1, Ordering::SeqCst);
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        let seconds = self.seconds_recorded.load(Ordering::SeqCst);
        fs::write(file, format!("{seconds} secondes")).map_err(|_| RecorderError::Finish)
    }
}

/// Notifications doublées : chaque message part dans un canal que le test lit.
struct FakeNotifier(Mutex<Sender<Notice>>);

impl Notifier for FakeNotifier {
    fn notify(&self, notice: Notice) {
        let _ = self.0.lock().expect("canal des notifications").send(notice);
    }
}

struct NoControls;

impl RecordingControls for NoControls {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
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
}

impl Drop for TempVideos {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Une session branchée sur les doublures, et ce que le test observe.
struct Setup {
    session: RecordingSession,
    notifier: Arc<dyn Notifier>,
    notices: Receiver<Notice>,
    seconds_recorded: Arc<AtomicU64>,
    recordings_started: Arc<AtomicU64>,
}

fn setup(rooms: u64) -> Setup {
    let seconds_recorded = Arc::new(AtomicU64::new(0));
    let recordings_started = Arc::new(AtomicU64::new(0));
    let (sender, notices) = mpsc::channel();
    let notifier: Arc<dyn Notifier> = Arc::new(FakeNotifier(Mutex::new(sender)));
    let disk = FakeDisk {
        rooms,
        checks: AtomicU64::new(0),
        seconds_recorded: Arc::clone(&seconds_recorded),
    };
    let guard = DiskGuard::new(Arc::new(disk), Arc::clone(&notifier), DiskLimits::default())
        .with_interval(Duration::from_millis(1));
    let recorder = FakeRecorder {
        file: None,
        seconds_recorded: Arc::clone(&seconds_recorded),
        started: Arc::clone(&recordings_started),
    };
    Setup {
        session: RecordingSession::new(Box::new(recorder)).with_disk_guard(guard),
        notifier,
        notices,
        seconds_recorded,
        recordings_started,
    }
}

fn context(videos: &TempVideos) -> Result<StartContext, SessionError> {
    Ok(StartContext {
        videos_root: videos.0.clone(),
        folder: Default::default(),
        moment: DEC_6_14_32,
        screen: SCREEN,
    })
}

// US-004-3 – Disque plein après 3 minutes : arrêt, vidéo de 3 minutes lisible, message
#[test]
fn full_disk_after_three_minutes_stops_and_keeps_the_video() {
    let videos = TempVideos::new("disk-full-running");
    // 180 mesures avec de la place (celle du démarrage comprise), puis plus rien.
    let setup = setup(THREE_MINUTES_OF_CHECKS);
    let shared = SharedRecording::from_session(setup.session);
    let service = RecordingService::new(shared, Arc::new(NoControls), setup.notifier);

    let started = service.toggle_with(|| context(&videos));
    assert!(matches!(started, ToggleOutcome::Started));
    let stopper = service.clone();
    service.watch(Arc::new(move || {
        matches!(stopper.stop_when_free(), ToggleOutcome::Stopped)
    }));

    let notice = setup
        .notices
        .recv_timeout(WAIT)
        .expect("message du disque plein");
    assert_eq!(notice, Notice::DiskFullStopped);
    assert!(!service.is_recording(), "l'enregistrement doit être arrêté");
    let video = videos.0.join("Wouzz").join("2026-12-06 14-32.mp4");
    let content = fs::read_to_string(video).expect("vidéo gardée dans Wouzz");
    assert_eq!(content, "180 secondes");
    assert_eq!(setup.seconds_recorded.load(Ordering::SeqCst), 180);
}

// US-004-3 – Disque déjà plein au démarrage : l'enregistrement ne démarre pas
#[test]
fn full_disk_at_start_prevents_recording() {
    let videos = TempVideos::new("disk-full-at-start");
    let mut setup = setup(0);

    let start_context = context(&videos).expect("contexte de démarrage");
    let result = setup.session.start(&start_context, &NoControls);

    assert!(matches!(result, Err(SessionError::DiskFull)));
    assert_eq!(setup.recordings_started.load(Ordering::SeqCst), 0);
    assert!(
        !videos.0.join("Wouzz").exists(),
        "aucune vidéo ni dossier créé"
    );
    assert_eq!(
        setup.notices.recv_timeout(WAIT).expect("message"),
        Notice::DiskFullAtStart
    );
}

// Cas limite du plan (sans scénario dans la spec) : disque plein, mais la vidéo n'a pas pu être
// finalisée → le message « vidéo gardée » ne part pas
#[test]
fn full_disk_message_is_not_sent_when_the_stop_failed() {
    let (sender, notices) = mpsc::channel();
    let disk = FakeDisk {
        rooms: 0,
        checks: AtomicU64::new(0),
        seconds_recorded: Arc::new(AtomicU64::new(0)),
    };
    let guard = DiskGuard::new(
        Arc::new(disk),
        Arc::new(FakeNotifier(Mutex::new(sender))),
        DiskLimits::default(),
    )
    .with_interval(Duration::from_millis(1));
    let (stopped_sender, stop_attempted) = mpsc::channel();

    let _watch = guard.watch(
        std::env::temp_dir(),
        Box::new(move || {
            let _ = stopped_sender.send(());
            false
        }),
    );

    stop_attempted
        .recv_timeout(WAIT)
        .expect("tentative d'arrêt");
    assert!(notices.recv_timeout(Duration::from_millis(200)).is_err());
}
