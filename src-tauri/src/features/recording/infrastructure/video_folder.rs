// Le dossier `Wouzz` des vidéos : créé au besoin, et fichier réservé sous un nom libre.
// Le fichier est créé (vide) en mode « création exclusive » : deux enregistrements qui démarrent
// en même temps ne peuvent donc jamais choisir le même nom ni s'écraser.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::features::recording::domain::video_naming::{LocalMoment, VideoNaming};

const FOLDER_NAME: &str = "Wouzz";
/// Garde-fou : plus de tentatives que cela signifie un dossier anormal, pas une simple collision.
const MAX_ATTEMPTS: usize = 1000;

/// Le dossier des vidéos de Wouzz, `<videos_root>\Wouzz` (pas forcément créé encore).
pub fn wouzz_folder(videos_root: &Path) -> PathBuf {
    videos_root.join(FOLDER_NAME)
}

/// Réserve `<videos_root>\Wouzz\<nom libre>.mp4` (dossier créé si absent) et renvoie son chemin.
pub fn reserve_video_file(videos_root: &Path, moment: LocalMoment) -> io::Result<PathBuf> {
    let folder = wouzz_folder(videos_root);
    fs::create_dir_all(&folder)?;
    let mut existing = existing_names(&folder)?;
    for _ in 0..MAX_ATTEMPTS {
        let name = VideoNaming::free_name(moment, &existing);
        let path = folder.join(&name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            // Pris entre-temps : on le compte parmi les noms existants et on recommence.
            Err(error) if error.kind() == ErrorKind::AlreadyExists => existing.push(name),
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("aucun nom de vidéo libre"))
}

fn existing_names(folder: &Path) -> io::Result<Vec<String>> {
    Ok(fs::read_dir(folder)?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect())
}
