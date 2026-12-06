// Renommer un fichier de Windows sans jamais en écraser un autre.
//
// `std::fs::rename` REMPLACE la cible si elle existe (`MOVEFILE_REPLACE_EXISTING`) : un « existe ? »
// suivi d'un `rename` laisserait un trou où une autre vidéo serait écrasée. `MoveFileExW` sans cet
// indicateur fait le contrôle et le renommage en une seule opération du système : il échoue si la
// cible existe, quelle que soit sa casse (NTFS ne distingue pas « A.mp4 » de « a.mp4 »). Renommer
// la même vidéo avec une autre casse reste permis. Aucune bibliothèque en plus : la crate
// `windows` et sa fonctionnalité `Win32_Storage_FileSystem` sont déjà là.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Storage::FileSystem::{MOVE_FILE_FLAGS, MoveFileExW};
use windows::core::PCWSTR;

use crate::features::recording::finish::MoveRefused;

// Codes d'erreur de Windows (`winerror.h`) qui disent quelque chose au créateur.
const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_PATH_NOT_FOUND: u32 = 3;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_SHARING_VIOLATION: u32 = 32;
const ERROR_LOCK_VIOLATION: u32 = 33;
const ERROR_FILE_EXISTS: u32 = 80;
const ERROR_ALREADY_EXISTS: u32 = 183;

/// Déplace `from` vers `to` ; échoue (et ne touche à rien) si `to` existe déjà.
pub fn move_without_replacing(from: &Path, to: &Path) -> Result<(), MoveRefused> {
    let from_wide = wide(from);
    let to_wide = wide(to);
    // SAFETY : les deux chaînes sont de l'UTF-16 terminé par zéro, valides pendant l'appel ; l'absence
    // de `MOVEFILE_REPLACE_EXISTING` (indicateurs à 0) est voulue : la cible existante fait échouer.
    unsafe {
        MoveFileExW(
            PCWSTR(from_wide.as_ptr()),
            PCWSTR(to_wide.as_ptr()),
            MOVE_FILE_FLAGS(0),
        )
    }
    .map_err(|error| refusal(win32_code(error.code().0)))
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Le code Windows d'un `HRESULT` venu d'une erreur système (`0x8007xxxx`).
fn win32_code(hresult: i32) -> u32 {
    (hresult as u32) & 0xFFFF
}

fn refusal(code: u32) -> MoveRefused {
    match code {
        ERROR_FILE_EXISTS | ERROR_ALREADY_EXISTS => MoveRefused::AlreadyExists,
        ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION | ERROR_ACCESS_DENIED => MoveRefused::InUse,
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => MoveRefused::NotFound,
        other => {
            eprintln!("renommage de la vidéo : erreur Windows {other}");
            MoveRefused::Other
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_codes_are_translated() {
        assert_eq!(refusal(183), MoveRefused::AlreadyExists);
        assert_eq!(refusal(80), MoveRefused::AlreadyExists);
        assert_eq!(refusal(32), MoveRefused::InUse);
        assert_eq!(refusal(2), MoveRefused::NotFound);
        assert_eq!(refusal(1234), MoveRefused::Other);
    }
}
