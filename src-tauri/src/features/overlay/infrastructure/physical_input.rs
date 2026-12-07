// État réel des touches et de la souris à l'instant présent (`GetAsyncKeyState`), pour les gestes
// qu'on suit à chaque image plutôt que par événement : un relâchement manqué n'y laisse rien bloqué.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_D, VK_LBUTTON, VK_RBUTTON, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};

/// Une touche est enfoncée en ce moment (état réel, pas celui de la file de messages).
fn is_key_down(key: i32) -> bool {
    // SAFETY : lecture de l'état d'une touche, sans pointeur.
    unsafe { GetAsyncKeyState(key) < 0 }
}

/// Ctrl, Maj et D (le raccourci des annotations) sont tous enfoncés.
pub fn is_chord_down() -> bool {
    [VK_CONTROL, VK_SHIFT, VK_D]
        .iter()
        .all(|key| is_key_down(i32::from(key.0)))
}

/// Le bouton principal de la souris est enfoncé. `GetAsyncKeyState` lit les boutons physiques :
/// si le créateur a inversé les boutons, le principal est le droit.
pub fn is_pointer_pressed() -> bool {
    // SAFETY : lecture d'un réglage système, sans pointeur.
    let is_swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let button = if is_swapped { VK_RBUTTON } else { VK_LBUTTON };
    is_key_down(i32::from(button.0))
}
