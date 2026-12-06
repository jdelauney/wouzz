// US-006 (@integration) : la fin d'un enregistrement. Le dossier des vidéos est un dossier
// temporaire unique, supprimé à la fin de chaque test ; « ouvrir » est une doublure qui note ce
// qu'on lui demande, au lieu de lancer le lecteur de Windows.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use common::TempFolder;
use wouzz_lib::features::recording::finish::{
    FinishDesk, OpenRefused, VideoAccessError, VideoFolder,
};
use wouzz_lib::features::recording::{FinishedVideo, VideoState};

const VIDEO_NAME: &str = "2026-12-06 14-32.mp4";
const FOUR_MINUTES_TWELVE: Duration = Duration::from_secs(252);

/// Le vrai dossier d'essai pour `exists` ; ce qu'on « ouvre » ou « affiche » est seulement noté.
#[derive(Default)]
struct RecordingFolder {
    opened: Mutex<Vec<PathBuf>>,
    revealed: Mutex<Vec<PathBuf>>,
}

impl VideoFolder for RecordingFolder {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn open(&self, path: &Path) -> Result<(), OpenRefused> {
        self.opened.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }

    fn reveal(&self, path: &Path) -> Result<(), OpenRefused> {
        self.revealed.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }
}

/// Une vidéo « enregistrée » dans `<dossier temporaire>\Wouzz`, son fichier bien présent.
fn recorded_video(folder: &TempFolder) -> FinishedVideo {
    let wouzz = folder.0.join("Wouzz");
    fs::create_dir_all(&wouzz).expect("dossier de test");
    let path = wouzz.join(VIDEO_NAME);
    fs::write(&path, b"mp4").expect("fichier de test");
    FinishedVideo::finalizing(path, FOUR_MINUTES_TWELVE)
}

fn ready_desk(folder: &TempFolder) -> (FinishDesk, u32) {
    let desk = FinishDesk::default();
    let id = desk.register(recorded_video(folder));
    desk.mark_ready(id);
    (desk, id)
}

// US-006-1 – Arrêt d'un enregistrement : la fenêtre affiche le nom et la durée, « Ouvrir » et « Afficher dans le dossier »
#[test]
fn ready_video_shows_its_name_and_duration_and_can_be_opened_and_revealed() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();

    let view = desk.view(id, &system).expect("vidéo connue");
    assert_eq!(view.name, "2026-12-06 14-32");
    assert_eq!(view.file_name, VIDEO_NAME);
    assert_eq!(view.duration, "4 min 12 s");
    assert_eq!(view.state, VideoState::Ready);

    let expected = folder.0.join("Wouzz").join(VIDEO_NAME);
    desk.open(id, &system).expect("ouverture");
    desk.reveal(id, &system).expect("affichage dans le dossier");
    assert_eq!(
        *system.opened.lock().unwrap(),
        std::slice::from_ref(&expected)
    );
    assert_eq!(
        *system.revealed.lock().unwrap(),
        std::slice::from_ref(&expected)
    );
}

// Vidéo encore en finalisation : le nom et la durée sont connus, mais rien ne s'ouvre encore
#[test]
fn video_still_finalizing_cannot_be_opened() {
    let folder = TempFolder::new();
    let desk = FinishDesk::default();
    let id = desk.register(recorded_video(&folder));
    let system = RecordingFolder::default();

    let view = desk.view(id, &system).expect("vidéo connue");
    assert_eq!(view.state, VideoState::Finalizing);
    assert_eq!(view.duration, "4 min 12 s");
    assert_eq!(desk.open(id, &system), Err(VideoAccessError::NotReady));
    assert!(system.opened.lock().unwrap().is_empty());
}

// US-006 – Vidéo supprimée entre-temps : « Ouvrir » le dit clairement
#[test]
fn deleted_video_is_reported_as_missing_when_opening() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();
    fs::remove_file(folder.0.join("Wouzz").join(VIDEO_NAME)).expect("suppression");

    let error = desk.open(id, &system).expect_err("vidéo supprimée");

    assert_eq!(error, VideoAccessError::Missing(VIDEO_NAME.to_string()));
    let message = error.message();
    assert!(message.contains("introuvable"), "{message}");
    assert!(message.contains(VIDEO_NAME), "{message}");
    assert!(message.contains(r"Vidéos\Wouzz"), "{message}");
    // Ni le chemin du système, ni une erreur brute.
    assert!(
        !message.contains(folder.0.to_string_lossy().as_ref()),
        "{message}"
    );
    assert!(system.opened.lock().unwrap().is_empty());
    assert_eq!(
        desk.view(id, &system).expect("vidéo connue").state,
        VideoState::Missing
    );
    assert!(matches!(
        desk.reveal(id, &system),
        Err(VideoAccessError::Missing(_))
    ));
}

// Vidéo disparue : le dossier, lui, reste ouvrable
#[test]
fn folder_stays_openable_when_the_video_is_missing() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();
    fs::remove_file(folder.0.join("Wouzz").join(VIDEO_NAME)).expect("suppression");

    desk.open_folder(id, &system).expect("dossier");

    assert_eq!(*system.opened.lock().unwrap(), [folder.0.join("Wouzz")]);
}

// Deux arrêts de suite : une fenêtre de fin par vidéo, chacune garde la sienne
#[test]
fn two_videos_in_a_row_keep_their_own_window_state() {
    let folder = TempFolder::new();
    let desk = FinishDesk::default();
    let first = desk.register(recorded_video(&folder));
    let second = desk.register(FinishedVideo::finalizing(
        folder.0.join("Wouzz").join("autre.mp4"),
        Duration::from_secs(45),
    ));
    desk.mark_ready(first);
    let system = RecordingFolder::default();

    assert_ne!(first, second);
    assert_eq!(desk.view(first, &system).unwrap().state, VideoState::Ready);
    let other = desk.view(second, &system).unwrap();
    assert_eq!(other.state, VideoState::Finalizing);
    assert_eq!(other.duration, "45 s");
    desk.forget(first);
    assert!(desk.view(first, &system).is_none());
    assert!(desk.view(second, &system).is_some());
}
