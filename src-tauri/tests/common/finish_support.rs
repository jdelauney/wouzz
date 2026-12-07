// Aides communes aux tests de la fin d'un enregistrement (`video_finish.rs`, `video_rename.rs`) :
// une vidéo « enregistrée » dans un dossier temporaire, et un dossier des vidéos de doublure.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use super::TempFolder;
use wouzz_lib::features::recording::FinishedVideo;
use wouzz_lib::features::recording::finish::{FinishDesk, MoveRefused, OpenRefused, VideoFolder};
use wouzz_lib::features::recording::infrastructure::video_move::move_without_replacing;

pub const VIDEO_NAME: &str = "2026-12-06 14-32.mp4";
pub const FOUR_MINUTES_TWELVE: Duration = Duration::from_secs(252);

/// Le vrai dossier d'essai pour `exists` ; ce qu'on « ouvre » ou « affiche » est seulement noté.
#[derive(Default)]
pub struct RecordingFolder {
    pub opened: Mutex<Vec<PathBuf>>,
    pub revealed: Mutex<Vec<PathBuf>>,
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

    // Le vrai renommage de Windows, dans le dossier d'essai : c'est lui qu'on éprouve.
    fn move_without_replacing(&self, from: &Path, to: &Path) -> Result<(), MoveRefused> {
        move_without_replacing(from, to)
    }
}

pub fn wouzz_dir(folder: &TempFolder) -> PathBuf {
    folder.0.join("Wouzz")
}

/// Une vidéo « enregistrée » dans `<dossier temporaire>\Wouzz`, son fichier bien présent.
pub fn recorded_video(folder: &TempFolder) -> FinishedVideo {
    let wouzz = wouzz_dir(folder);
    fs::create_dir_all(&wouzz).expect("dossier de test");
    let path = wouzz.join(VIDEO_NAME);
    fs::write(&path, b"mp4").expect("fichier de test");
    FinishedVideo::finalizing(path, FOUR_MINUTES_TWELVE)
}

pub fn ready_desk(folder: &TempFolder) -> (FinishDesk, u32) {
    let desk = FinishDesk::default();
    let id = desk.register(recorded_video(folder));
    desk.mark_ready(id);
    (desk, id)
}
