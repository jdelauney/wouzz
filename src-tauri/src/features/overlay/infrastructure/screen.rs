// Le curseur et l'écran qui le porte, tels que Windows les donne : position, visibilité, échelle
// (ppp) et zone utile (hors barre des tâches). Partagé par l'anneau et le bandeau des touches.

use windows::Win32::Foundation::{LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, GetCursorInfo, GetCursorPos,
};

/// Résolution d'un écran à 100 % d'échelle.
pub const STANDARD_DPI: u32 = 96;

/// Position du curseur ; `None` si Windows ne la donne pas (bureau verrouillé).
pub fn cursor_position() -> Option<POINT> {
    let mut cursor = POINT::default();
    // SAFETY : `cursor` vit jusqu'au retour de l'appel.
    unsafe { GetCursorPos(&mut cursor) }.ok().map(|()| cursor)
}

/// Windows masque le curseur (vidéo plein écran, saisie) : l'anneau le suit.
/// En cas d'échec de lecture, on le considère visible plutôt que de faire disparaître l'anneau.
pub fn is_cursor_visible() -> bool {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` vit jusqu'au retour de l'appel, `cbSize` est renseigné.
    match unsafe { GetCursorInfo(&mut info) } {
        Ok(()) => info.flags.0 & CURSOR_SHOWING.0 != 0,
        Err(_) => true,
    }
}

/// Résolution (en ppp) de l'écran qui contient le point ; 96 si Windows ne la donne pas.
pub fn monitor_dpi(point: POINT) -> u32 {
    // SAFETY : appel Win32 sans pointeur à garder.
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let (mut dpi_x, mut dpi_y) = (0, 0);
    // SAFETY : `dpi_x` et `dpi_y` vivent jusqu'au retour de l'appel.
    match unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) } {
        Ok(()) if dpi_x > 0 => dpi_x,
        _ => STANDARD_DPI,
    }
}

/// Zone utile (sans la barre des tâches) de l'écran qui contient le point ; `None` si Windows
/// ne la donne pas.
pub fn work_area(point: POINT) -> Option<RECT> {
    // SAFETY : appel Win32 sans pointeur à garder.
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` vit jusqu'au retour de l'appel, `cbSize` est renseigné.
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .as_bool()
        .then_some(info.rcWork)
}

/// Écran entier (barre des tâches comprise) qui contient le point, en pixels du bureau ; `None`
/// si Windows ne le donne pas.
pub fn monitor_bounds(point: POINT) -> Option<RECT> {
    // SAFETY : appel Win32 sans pointeur à garder.
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` vit jusqu'au retour de l'appel, `cbSize` est renseigné.
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .as_bool()
        .then_some(info.rcMonitor)
}

/// Tous les écrans branchés (barre des tâches comprise), en pixels du bureau.
pub fn all_monitor_bounds() -> Vec<RECT> {
    let mut bounds: Vec<RECT> = Vec::new();
    // SAFETY : `bounds` vit jusqu'au retour de l'appel, et la fonction de rappel n'est appelée
    // que pendant celui-ci.
    let _ = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM(&mut bounds as *mut Vec<RECT> as isize),
        )
    };
    bounds
}

unsafe extern "system" fn collect_monitor(
    _monitor: HMONITOR,
    _context: HDC,
    bounds: *mut RECT,
    list: LPARAM,
) -> windows::core::BOOL {
    // SAFETY : `list` est le `Vec<RECT>` de `all_monitor_bounds`, `bounds` un rectangle valide.
    unsafe { (*(list.0 as *mut Vec<RECT>)).push(*bounds) };
    true.into()
}
