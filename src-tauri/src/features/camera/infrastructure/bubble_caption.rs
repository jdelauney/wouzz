// Garde la barre de titre Windows cachée sur la bulle caméra. tao laisse `WS_CAPTION` aux fenêtres sans
// décoration et masque seulement la zone non cliente ; or la bulle est découpée par `SetWindowRgn`, donc
// DWM ne rend plus son cadre et `DefWindowProc(WM_NCACTIVATE)` peint la barre classique « Wouzz » par-dessus
// l'image pendant un déplacement. Un sous-classement de la seule bulle transmet `WM_NCACTIVATE` avec
// lParam = -1 (« ne repeins pas la zone non cliente ») : tao reçoit toujours le message, son état actif reste juste.

use std::ffi::c_void;

use tauri::{AppHandle, WebviewWindow};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{WM_NCACTIVATE, WM_NCDESTROY};

/// Identifiant du sous-classement : unique pour la bulle, qui n'en porte qu'un.
const CAPTION_GUARD_ID: usize = 1;

/// lParam de `WM_NCACTIVATE` qui interdit à `DefWindowProc` de repeindre la zone non cliente.
const KEEP_NON_CLIENT_AREA: isize = -1;

/// Pose le sous-classement sur la bulle. `SetWindowSubclass` exige le fil qui possède la fenêtre (le fil
/// principal de Tauri) alors que la bulle se crée ailleurs : la pose y est envoyée, sans bloquer la création.
/// Un échec est journalisé et laisse la bulle telle quelle.
pub(super) fn hide_caption(app: &AppHandle, window: &WebviewWindow) {
    let handle = match window.hwnd() {
        Ok(handle) => handle,
        Err(error) => {
            eprintln!("barre de titre de la bulle caméra : poignée absente : {error}");
            return;
        }
    };
    // Le HWND ne traverse pas les fils : on passe sa valeur, rebâtie sur le fil principal.
    let raw_handle = handle.0 as isize;
    let queued = app.run_on_main_thread(move || {
        // SAFETY : exécuté sur le fil principal, qui possède la fenêtre ; `caption_guard` est une
        // `extern "system"` valable pendant toute la vie du processus.
        let installed = unsafe {
            SetWindowSubclass(
                HWND(raw_handle as *mut c_void),
                Some(caption_guard),
                CAPTION_GUARD_ID,
                0,
            )
        };
        if !installed.as_bool() {
            eprintln!("barre de titre de la bulle caméra : sous-classement refusé par Windows");
        }
    });
    if let Err(error) = queued {
        eprintln!("barre de titre de la bulle caméra : pose impossible : {error}");
    }
}

/// Procédure du sous-classement : seul `WM_NCACTIVATE` change ; le reste passe tel quel.
///
/// SAFETY : appelée par Windows sur le fil de la fenêtre, avec des arguments valides pour `DefSubclassProc`.
unsafe extern "system" fn caption_guard(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    subclass_id: usize,
    _ref_data: usize,
) -> LRESULT {
    match message {
        // SAFETY : mêmes arguments que ceux reçus, lParam excepté.
        WM_NCACTIVATE => unsafe {
            DefSubclassProc(hwnd, message, wparam, LPARAM(KEEP_NON_CLIENT_AREA))
        },
        WM_NCDESTROY => {
            // SAFETY : la documentation demande de retirer le sous-classement avant la fin de la fenêtre.
            unsafe {
                let _ = RemoveWindowSubclass(hwnd, Some(caption_guard), subclass_id);
                DefSubclassProc(hwnd, message, wparam, lparam)
            }
        }
        // SAFETY : transmission inchangée au reste de la chaîne.
        _ => unsafe { DefSubclassProc(hwnd, message, wparam, lparam) },
    }
}
