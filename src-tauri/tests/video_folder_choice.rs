// US-016 (@integration) : la caméra de la bulle et le dossier des vidéos choisis dans les Réglages. La
// boîte « Choisir un dossier » de Windows est remplacée par une doublure ; les dossiers sont des
// dossiers temporaires. L'enregistreur Windows est remplacé par une doublure qui écrit un fichier à l'arrêt.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_shape::BubbleShape;
use wouzz_lib::features::recording::infrastructure::video_folder::FolderChoice;
use wouzz_lib::features::recording::{
    LocalMoment, Recorder, RecorderError, RecordingControls, RecordingSession, ScreenTarget,
    StartContext,
};
use wouzz_lib::features::settings::domain::appearance::{Section, Setting, SettingValue};
use wouzz_lib::features::settings::domain::video_folder_choice::{
    FolderPicker, FolderRefused, PickFailed, choose_folder,
};
use wouzz_lib::features::settings::infrastructure::folder_picker::can_write_in;

const DEC_7_9_06: LocalMoment = LocalMoment {
    year: 2026,
    month: 12,
    day: 7,
    hour: 9,
    minute: 6,
};

const SCREEN: ScreenTarget = ScreenTarget {
    handle: 1,
    left: 0,
    top: 0,
    width: 1920,
    height: 1080,
};

/// Doublure de la boîte « Choisir un dossier » : la personne « choisit » toujours ce dossier.
struct ChosenByPerson(Option<PathBuf>);

impl FolderPicker for ChosenByPerson {
    fn pick(&self, _owner: Option<isize>) -> Result<Option<PathBuf>, PickFailed> {
        Ok(self.0.clone())
    }
}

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

struct NoControls;

impl RecordingControls for NoControls {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
}

/// Dossier temporaire, supprimé à la fin du test.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("wouzz-folder-{name}-{}", process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("dossier temporaire");
        Self(root)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Un enregistrement complet, avec le dossier choisi tel qu'il serait lu au démarrage.
fn record_once(videos_root: &Path, chosen: Option<PathBuf>) -> (PathBuf, FolderChoice) {
    let folder = FolderChoice::resolve(chosen);
    let mut session = RecordingSession::new(Box::<FakeRecorder>::default());
    let context = StartContext {
        videos_root: videos_root.to_path_buf(),
        folder: folder.clone(),
        moment: DEC_7_9_06,
        screen: SCREEN,
    };
    session.start(&context, &NoControls).expect("démarrage");
    (session.stop().expect("arrêt"), folder)
}

// US-016-1 – Dossier « D:\Tutoriels » : la vidéo suivante y est
#[test]
fn next_video_goes_to_the_chosen_folder() {
    let videos = Temp::new("videos");
    let tutorials = Temp::new("tutoriels");

    let (file, folder) = record_once(videos.path(), Some(tutorials.path().to_path_buf()));

    assert_eq!(file, tutorials.path().join("2026-12-07 09-06.mp4"));
    assert!(file.exists());
    assert!(!folder.is_missing());
    assert!(
        !videos.path().join("Wouzz").exists(),
        "rien dans Vidéos\\Wouzz"
    );
}

// Cas limite du plan – dossier absent au démarrage (clé USB retirée) : Vidéos\Wouzz, et le créateur est prévenu
#[test]
fn missing_folder_at_start_falls_back_to_the_wouzz_folder() {
    let videos = Temp::new("videos-repli");
    let usb_key = Temp::new("cle-usb");
    let removed = usb_key.path().join("Tutoriels");

    let (file, folder) = record_once(videos.path(), Some(removed));

    assert_eq!(
        file,
        videos.path().join("Wouzz").join("2026-12-07 09-06.mp4")
    );
    assert!(file.exists());
    assert!(folder.is_missing(), "la notification part");
}

// Cas limite du plan – dossier en lecture seule : refusé, message, ancien dossier gardé
#[test]
fn folder_that_cannot_be_written_is_refused_and_the_old_one_is_kept() {
    let settings = TempFolder::new();
    let service = settings.service();
    let old = Temp::new("ancien");
    service
        .save_video_folder(Some(old.path().to_string_lossy().into_owned()))
        .expect("écriture");
    // Un dossier qui n'existe plus ne peut recevoir aucun fichier : même issue qu'un dossier en lecture seule.
    let unwritable = old.path().join("lecture-seule");

    let chosen = choose_folder(&ChosenByPerson(Some(unwritable)), None, can_write_in);

    let refusal = chosen.expect_err("refusé");
    assert_eq!(refusal, FolderRefused::NotWritable);
    assert!(
        !refusal.message().contains(":\\"),
        "aucun chemin dans le message"
    );
    assert_eq!(service.video_folder(), Some(old.path().to_path_buf()));
}

// US-016-2 – Le dossier choisi est retrouvé à la relance ; annuler la boîte ne change rien
#[test]
fn chosen_folder_is_kept_at_relaunch_and_cancelling_changes_nothing() {
    let settings = TempFolder::new();
    let tutorials = Temp::new("tutoriels-relance");
    let service = settings.service();

    let cancelled = choose_folder(&ChosenByPerson(None), None, can_write_in);
    assert_eq!(cancelled, Ok(None));
    assert_eq!(service.video_folder(), None);

    let chosen = choose_folder(
        &ChosenByPerson(Some(tutorials.path().to_path_buf())),
        None,
        can_write_in,
    )
    .expect("accepté")
    .expect("un dossier");
    service
        .save_video_folder(Some(chosen.to_string_lossy().into_owned()))
        .expect("écriture");

    assert_eq!(
        settings.service().video_folder(),
        Some(tutorials.path().to_path_buf())
    );
}

// US-016-4 – « Rétablir » : Vidéos\Wouzz, bulle ronde, caméra par défaut ; chaque rubrique seule
#[test]
fn reset_brings_back_the_default_folder_the_round_bubble_and_the_default_camera() {
    let settings = TempFolder::new();
    let service = settings.service();
    let state = service.appearance_state();
    service
        .save_camera_device(Some("Caméra USB Lumo".to_string()))
        .expect("écriture");
    service
        .save_video_folder(Some("D:\\Tutoriels".to_string()))
        .expect("écriture");
    state
        .apply(
            Setting::CameraShape,
            &SettingValue::Choice("rounded_square".to_string()),
        )
        .unwrap();
    state
        .apply(Setting::RingSize, &SettingValue::Number(32))
        .unwrap();
    service.save_appearance().expect("écriture");
    assert_eq!(state.current().camera.shape, BubbleShape::RoundedSquare);

    state.reset(Section::Camera);
    service.save_reset(Section::Camera).expect("écriture");

    let after_camera = settings.service();
    assert_eq!(after_camera.camera_device(), None);
    assert_eq!(
        after_camera.appearance_state().current().camera.shape,
        BubbleShape::Round
    );
    assert_eq!(
        after_camera.video_folder(),
        Some(PathBuf::from("D:\\Tutoriels")),
        "la rubrique Enregistrement n'a pas bougé"
    );
    assert_eq!(after_camera.appearance_state().current().ring.size, 32);

    state.reset(Section::Recording);
    service.save_reset(Section::Recording).expect("écriture");

    assert_eq!(settings.service().video_folder(), None);
}

// US-016-1 – Une forme inconnue est refusée ; seuls « round » et « rounded_square » existent
#[test]
fn bubble_shape_accepts_two_values_only() {
    let settings = TempFolder::new();
    let state = settings.service().appearance_state();

    let unknown = state.apply(
        Setting::CameraShape,
        &SettingValue::Choice("etoile".to_string()),
    );
    let by_number = state.apply(Setting::CameraShape, &SettingValue::Number(1));

    assert!(unknown.is_err() && by_number.is_err());
    assert_eq!(state.current().camera.shape, BubbleShape::Round);
}
