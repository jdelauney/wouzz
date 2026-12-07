// US-004 (@integration) : le nom des vidéos et leur dossier. L'enregistreur Windows est remplacé par
// une doublure qui écrit un fichier à l'arrêt ; le dossier « Vidéos » est un dossier temporaire.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use wouzz_lib::features::recording::{
    LocalMoment, Recorder, RecorderError, RecordingControls, RecordingSession, ScreenTarget,
    StartContext,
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

/// Doublure : « enregistre » en écrivant quelques octets dans le fichier à l'arrêt.
#[derive(Default)]
struct FakeRecorder {
    file: Option<PathBuf>,
}

impl Recorder for FakeRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"nouvelle video").map_err(|_| RecorderError::Finish)
    }
}

/// Doublure des fenêtres de contrôle : ni compte à rebours ni barre dans ces tests.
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

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempVideos {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn record_once(videos: &Path) -> PathBuf {
    let mut session = RecordingSession::new(Box::<FakeRecorder>::default());
    let context = StartContext {
        videos_root: videos.to_path_buf(),
        folder: Default::default(),
        moment: DEC_6_14_32,
        screen: SCREEN,
    };
    session.start(&context, &NoControls).expect("démarrage");
    session.stop().expect("arrêt")
}

// US-004-1 – Démarrage le 6 décembre 2026 à 14 h 32 : vidéo « 2026-12-06 14-32.mp4 »
#[test]
fn video_is_named_after_start_date_and_time() {
    let videos = TempVideos::new("naming");
    let file = record_once(videos.path());
    assert_eq!(
        file,
        videos.path().join("Wouzz").join("2026-12-06 14-32.mp4")
    );
    assert!(file.exists());
}

// US-004-1 – Deux enregistrements dans la même minute : le premier n'est pas écrasé
#[test]
fn second_recording_in_the_same_minute_keeps_the_first() {
    let videos = TempVideos::new("same-minute");
    let first = record_once(videos.path());
    fs::write(&first, b"premiere video").expect("contenu de la première vidéo");

    let second = record_once(videos.path());

    assert_eq!(
        second,
        videos.path().join("Wouzz").join("2026-12-06 14-32 (2).mp4")
    );
    assert_eq!(fs::read(&first).expect("première vidéo"), b"premiere video");
}

// Cas limite du plan (sans scénario dans la spec) : le dossier « Vidéos/Wouzz » absent est créé.
#[test]
fn missing_wouzz_folder_is_created() {
    let videos = TempVideos::new("missing-folder");
    assert!(!videos.path().join("Wouzz").exists());

    record_once(videos.path());

    assert!(videos.path().join("Wouzz").is_dir());
}
