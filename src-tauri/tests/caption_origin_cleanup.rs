// US-033 (audit S9) : chaque origine des sous-titres garde le chemin de sa vidéo à côté ; au lancement,
// les origines dont la vidéo n'existe plus sont effacées, et un renommage garde le chemin à jour. Le vrai
// disque (dossier temporaire, jamais le vrai `%LOCALAPPDATA%`), aucune fenêtre.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_edit::EditedCaptions;
use wouzz_lib::features::captions::domain::srt_reader::SrtReader;
use wouzz_lib::features::captions::editing_session::CaptionOriginStore;
use wouzz_lib::features::captions::infrastructure::caption_origin_store::FileCaptionOriginStore;

const SRT: &str = "1\n00:01:24,300 --> 00:01:27,900\ntableau croisé dinamique\n\n\
2\n00:02:10,000 --> 00:02:11,500\neuh voilà\n\n";

fn captions() -> EditedCaptions {
    EditedCaptions::from_cues(&SrtReader::read_bytes(SRT.as_bytes()))
}

fn video_in(folder: &TempFolder, name: &str) -> PathBuf {
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join(name);
    fs::write(&video, b"video").expect("vidéo de test");
    video
}

fn store(folder: &TempFolder) -> FileCaptionOriginStore {
    FileCaptionOriginStore::new(folder.0.join("origine"))
}

/// Le nombre de fichiers d'un dossier (0 si le dossier n'existe pas).
fn count_files(folder: &Path) -> usize {
    fs::read_dir(folder).map_or(0, |entries| entries.count())
}

// Vidéo encore là : son origine est gardée au lancement, avec son chemin
#[test]
fn an_origin_whose_video_exists_is_kept_at_launch() {
    let folder = TempFolder::new();
    let video = video_in(&folder, "2026-12-08 10-00.mp4");
    let store = store(&folder);
    store
        .keep_once(&video, &captions())
        .expect("origine gardée");

    store.clean_orphans();

    assert_eq!(count_files(&folder.0.join("origine")), 1);
    assert_eq!(count_files(&folder.0.join("origine-videos")), 1);
}

// Vidéo supprimée : au lancement, son origine et son chemin sont effacés
#[test]
fn an_origin_whose_video_is_gone_is_removed_at_launch() {
    let folder = TempFolder::new();
    let video = video_in(&folder, "a supprimer.mp4");
    let store = store(&folder);
    store
        .keep_once(&video, &captions())
        .expect("origine gardée");
    fs::remove_file(&video).expect("suppression de la vidéo");

    store.clean_orphans();

    assert_eq!(
        count_files(&folder.0.join("origine")),
        0,
        "l'origine est effacée"
    );
    assert_eq!(
        count_files(&folder.0.join("origine-videos")),
        0,
        "son chemin part avec elle"
    );
}

// Vidéo renommée : le chemin suit le renommage, donc le lancement garde l'origine de la vidéo renommée
#[test]
fn a_renamed_video_keeps_its_origin_at_launch() {
    let folder = TempFolder::new();
    let video = video_in(&folder, "avant.mp4");
    let store = store(&folder);
    store
        .keep_once(&video, &captions())
        .expect("origine gardée");
    let renamed = folder.0.join("Mon tutoriel.mp4");
    fs::rename(&video, &renamed).expect("renommage de la vidéo");

    store
        .follow_rename(&video, &renamed)
        .expect("l'origine suit");
    store.clean_orphans();

    assert_eq!(
        count_files(&folder.0.join("origine")),
        1,
        "un chemin resté sur l'ancien nom effacerait cette origine"
    );
    assert_eq!(count_files(&folder.0.join("origine-videos")), 1);
}
