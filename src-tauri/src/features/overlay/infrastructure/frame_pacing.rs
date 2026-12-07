// Rythme et messages du fil du calque : vider la file de messages Win32 de ce fil, et caler le dessin
// sur le rafraîchissement de l'écran.

use std::thread;
use std::time::Duration;

use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
};

/// Attente quand le compositeur de Windows ne donne pas le rythme (DwmFlush en échec).
const FALLBACK_FRAME_DELAY: Duration = Duration::from_millis(16);

/// Traite les messages en attente de ce fil (une fenêtre Win32 ne vit que si son fil les lit).
pub fn pump_messages() {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; les messages sont ceux de ce fil.
    while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
        // SAFETY : message reçu par ce fil, valide pendant l'appel.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// Cale le dessin sur le rafraîchissement de l'écran : une position lue par image affichée.
pub fn wait_for_next_frame() {
    // SAFETY : appel Win32 sans paramètre.
    if unsafe { DwmFlush() }.is_err() {
        thread::sleep(FALLBACK_FRAME_DELAY);
    }
}
