// Ce que Windows dit au moment de démarrer : le dossier Vidéos de la session, l'heure locale et
// l'écran qui porte le curseur.

use std::path::PathBuf;

use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::{FOLDERID_Videos, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

use crate::features::overlay::infrastructure::screen::cursor_position;
use crate::features::recording::ScreenTarget;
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

/// L'écran qui porte le curseur à cet instant ; `None` si Windows ne donne ni le curseur ni l'écran.
pub fn screen_under_cursor() -> Option<ScreenTarget> {
    let point = cursor_position()?;
    // SAFETY : appel Win32 sans pointeur à garder.
    let handle = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    screen_of(handle)
}

/// L'écran désigné par sa poignée ; `None` s'il n'existe plus (écran débranché depuis).
pub fn screen_of_handle(handle: isize) -> Option<ScreenTarget> {
    screen_of(HMONITOR(handle as *mut _))
}

fn screen_of(handle: HMONITOR) -> Option<ScreenTarget> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` vit jusqu'au retour de l'appel, `cbSize` est renseigné.
    if !unsafe { GetMonitorInfoW(handle, &mut info) }.as_bool() {
        return None;
    }
    let bounds = info.rcMonitor;
    Some(ScreenTarget {
        handle: handle.0 as isize,
        left: bounds.left,
        top: bounds.top,
        width: u32::try_from(bounds.right - bounds.left).ok()?,
        height: u32::try_from(bounds.bottom - bounds.top).ok()?,
    })
}
