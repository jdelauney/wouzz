// État réel des touches et de la souris à l'instant présent (`GetAsyncKeyState`), pour les gestes
// qu'on suit à chaque image plutôt que par événement : un relâchement manqué n'y laisse rien bloqué.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_LWIN, VK_MENU, VK_RBUTTON, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};

use crate::features::input::domain::shortcut::Shortcut;

/// Une touche est enfoncée en ce moment (état réel, pas celui de la file de messages).
fn is_key_down(key: i32) -> bool {
    // SAFETY : lecture de l'état d'une touche, sans pointeur.
    unsafe { GetAsyncKeyState(key) < 0 }
}

/// Tous les modificateurs et la touche du raccourci sont enfoncés (les annotations : par défaut Ctrl, Maj et D).
/// Un modificateur de plus enfoncé que ceux du raccourci ne l'empêche pas.
pub fn is_chord_down(shortcut: Shortcut) -> bool {
    let is_win_down = is_key_down(i32::from(VK_LWIN.0)) || is_key_down(i32::from(VK_RWIN.0));
    [
        (shortcut.ctrl, is_key_down(i32::from(VK_CONTROL.0))),
        (shortcut.alt, is_key_down(i32::from(VK_MENU.0))),
        (shortcut.shift, is_key_down(i32::from(VK_SHIFT.0))),
        (shortcut.win, is_win_down),
    ]
    .iter()
    .all(|(is_required, is_down)| !is_required || *is_down)
        && is_key_down(shortcut.key as i32)
}

/// Le bouton principal de la souris est enfoncé. `GetAsyncKeyState` lit les boutons physiques :
/// si le créateur a inversé les boutons, le principal est le droit.
pub fn is_pointer_pressed() -> bool {
    // SAFETY : lecture d'un réglage système, sans pointeur.
    let is_swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let button = if is_swapped { VK_RBUTTON } else { VK_LBUTTON };
    is_key_down(i32::from(button.0))
}
