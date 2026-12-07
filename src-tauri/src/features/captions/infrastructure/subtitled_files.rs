// Fichiers qui entourent la version sous-titrée (voir `subtitled_video.rs`) : le nettoyage des `.part`
// laissés par un arrêt brutal de Wouzz, et le message « place sur le disque » quand l'encodeur échoue
// sur un disque presque plein.

use std::fs;
use std::path::Path;

use super::subtitled_video::SubtitledError;
use crate::features::recording::DiskSpace;
use crate::features::recording::infrastructure::disk_space::VolumeDiskSpace;

/// En dessous de cette place libre, un échec de l'encodeur se dit « place sur le disque » au créateur.
const LOW_DISK_BYTES: u64 = 64 * 1024 * 1024;

/// Un échec de l'encodeur sur un disque presque plein devient une erreur d'écriture, qui parle de la
/// place sur le disque. Les autres erreurs restent telles quelles.
pub(super) fn disk_or_encoder_error(error: SubtitledError, part: &Path) -> SubtitledError {
    let is_nearly_full = part
        .parent()
        .and_then(|folder| VolumeDiskSpace.free_bytes(folder))
        .is_some_and(|free| free < LOW_DISK_BYTES);
    if error == SubtitledError::CannotEncode && is_nearly_full {
        return SubtitledError::CannotWrite;
    }
    error
}

/// Au lancement : efface les `.part` qu'une création interrompue (Wouzz quitté) a laissés dans le
/// dossier des vidéos. Non récursif : seuls les noms de fichiers de travail sont visés.
pub fn clean_leftover_parts(videos_folder: &Path) {
    let Ok(entries) = fs::read_dir(videos_folder) else {
        return;
    };
    for entry in entries.flatten() {
        let is_part = entry.file_name().to_str().is_some_and(is_subtitled_part);
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if !(is_part && is_file) {
            continue;
        }
        if fs::remove_file(entry.path()).is_err() {
            eprintln!("version sous-titrée : fichier de travail restant non effacé");
        }
    }
}

/// Vrai pour un nom produit par `target_and_part` : `.<nom> (sous-titres).mp4.part`, avec ou sans
/// ` (N)` avant `.mp4`.
fn is_subtitled_part(name: &str) -> bool {
    let Some(named) = name
        .strip_prefix('.')
        .and_then(|rest| rest.strip_suffix(".part"))
    else {
        return false;
    };
    let Some(stem) = named.strip_suffix(".mp4") else {
        return false;
    };
    if stem.ends_with(" (sous-titres)") {
        return true;
    }
    stem.rsplit_once(" (sous-titres) (")
        .and_then(|(_, number)| number.strip_suffix(')'))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}
