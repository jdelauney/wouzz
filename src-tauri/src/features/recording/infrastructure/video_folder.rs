// Le dossier des vidéos : `Vidéos\Wouzz` (créé au besoin) ou le dossier choisi dans les Réglages
// (US-016), et fichier réservé sous un nom libre.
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

/// Où la prochaine vidéo est rangée, décidé au démarrage de l'enregistrement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FolderChoice {
    /// Aucun dossier choisi : `Vidéos\Wouzz`.
    #[default]
    Standard,
    /// Le dossier choisi dans les Réglages, présent au démarrage.
    Custom(PathBuf),
    /// Un dossier avait été choisi mais il est absent (clé USB retirée) : `Vidéos\Wouzz`, et le
    /// créateur en est prévenu.
    CustomMissing,
}

impl FolderChoice {
    /// Le dossier choisi s'il existe encore, sinon le repli sur `Vidéos\Wouzz`. Aucun dossier choisi :
    /// le dossier habituel.
    pub fn resolve(chosen: Option<PathBuf>) -> Self {
        match chosen {
            None => Self::Standard,
            Some(folder) if folder.is_dir() => Self::Custom(folder),
            Some(_) => Self::CustomMissing,
        }
    }

    /// Le dossier qui reçoit la vidéo : le dossier choisi tel quel, ou `<videos_root>\Wouzz`.
    pub fn target(&self, videos_root: &Path) -> PathBuf {
        match self {
            Self::Custom(folder) => folder.clone(),
            Self::Standard | Self::CustomMissing => wouzz_folder(videos_root),
        }
    }

    /// Le créateur doit apprendre que son dossier est introuvable.
    pub fn is_missing(&self) -> bool {
        *self == Self::CustomMissing
    }
}

/// Réserve `<folder>\<nom libre>.mp4` (dossier créé si absent) et renvoie son chemin.
pub fn reserve_video_file(folder: &Path, moment: LocalMoment) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let mut existing = existing_names(folder)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("wouzz-folder-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("dossier temporaire");
        folder
    }

    #[test]
    fn without_a_choice_the_videos_go_to_the_wouzz_folder() {
        let root = Path::new("C:\\Users\\Lumo\\Videos");
        assert_eq!(FolderChoice::resolve(None), FolderChoice::Standard);
        assert_eq!(FolderChoice::Standard.target(root), wouzz_folder(root));
    }

    #[test]
    fn a_chosen_folder_that_exists_receives_the_videos_as_they_are() {
        let chosen = temp_folder("choisi");
        let choice = FolderChoice::resolve(Some(chosen.clone()));
        assert_eq!(choice, FolderChoice::Custom(chosen.clone()));
        assert_eq!(choice.target(Path::new("C:\\Videos")), chosen);
        assert!(!choice.is_missing());
        let _ = fs::remove_dir_all(&chosen);
    }

    #[test]
    fn a_chosen_folder_that_is_gone_falls_back_to_the_wouzz_folder_and_says_so() {
        let gone = temp_folder("parti").join("D-Tutoriels");
        let choice = FolderChoice::resolve(Some(gone));
        assert_eq!(choice, FolderChoice::CustomMissing);
        assert!(choice.is_missing());
        let root = Path::new("C:\\Videos");
        assert_eq!(choice.target(root), wouzz_folder(root));
    }
}
