// Ce que Windows dit au moment de démarrer : le dossier Vidéos de la session et l'heure locale.

use std::path::PathBuf;

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::{FOLDERID_Videos, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

use crate::features::recording::domain::video_naming::LocalMoment;

/// Dossier Vidéos de la session Windows (il peut être déplacé par le créateur) ; `None` si
/// Windows ne le donne pas.
pub fn videos_folder() -> Option<PathBuf> {
    // SAFETY : l'identifiant est une constante valide ; Windows renvoie une chaîne qu'il nous
    // revient de libérer.
    let raw = unsafe { SHGetKnownFolderPath(&FOLDERID_Videos, KF_FLAG_DEFAULT, None) }.ok()?;
    // SAFETY : `raw` est une chaîne UTF-16 terminée par zéro, valide jusqu'à `CoTaskMemFree`.
    let folder = unsafe { raw.to_string() }.ok().map(PathBuf::from);
    // SAFETY : mémoire allouée par `SHGetKnownFolderPath`, libérée une seule fois, après la copie.
    unsafe { CoTaskMemFree(Some(raw.0.cast_const().cast())) };
    folder
}

/// Date et heure locales à la minute près.
pub fn local_moment() -> LocalMoment {
    // SAFETY : appel Win32 sans paramètre.
    let now = unsafe { GetLocalTime() };
    LocalMoment {
        year: now.wYear,
        month: now.wMonth as u8,
        day: now.wDay as u8,
        hour: now.wHour as u8,
        minute: now.wMinute as u8,
    }
}
