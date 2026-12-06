// Aides communes aux fils des hooks bas niveau (souris, clavier) : chacun pose son hook sur un fil
// à lui et y fait tourner une boucle de messages, sans laquelle Windows n'appelle jamais le hook.

use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, PM_NOREMOVE, PeekMessageW};

/// Crée la file de messages du fil (sans elle, `PostThreadMessageW` échouerait) et renvoie son numéro.
pub fn thread_id_with_queue() -> u32 {
    let mut message = MSG::default();
    // SAFETY : `message` vit jusqu'au retour ; `PM_NOREMOVE` ne retire rien, il crée la file.
    let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };
    // SAFETY : appel Win32 sans paramètre.
    unsafe { GetCurrentThreadId() }
}

/// Windows appelle la procédure du hook depuis cette boucle : elle doit tourner sans relâche
/// jusqu'au message `WM_QUIT` qui arrête le hook.
pub fn run_message_loop() {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` renvoie 0 sur `WM_QUIT`.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {}
}
