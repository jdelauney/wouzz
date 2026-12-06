// Raccourci global Ctrl + Maj + R (`RegisterHotKey`) : démarre ou arrête l'enregistrement, quelle que
// soit l'application au premier plan. Windows poste `WM_HOTKEY` dans la file du fil qui a posé le
// raccourci : ce fil a donc sa propre boucle de messages, qui ne fait rien d'autre que réveiller
// l'action reçue (elle part aussitôt sur un autre fil : cette boucle n'est jamais bloquée).
// Contrairement à un hook, le raccourci n'écoute que cette combinaison : aucune autre touche n'est vue.

use std::sync::Mutex;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, MSG, PostThreadMessageW, WM_HOTKEY, WM_QUIT,
};

use super::hook_thread::thread_id_with_queue;

/// Identifiant du raccourci, propre à ce fil : seul Ctrl + Maj + R est posé.
const HOTKEY_ID: i32 = 1;
/// Code de touche virtuel de la lettre R.
const KEY_R: u32 = 0x52;

/// Raccourci en marche, dans son propre fil. `stop` (ou la destruction de l'objet) retire le
/// raccourci et attend le fil. Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, d'où
/// l'arrêt explicite sur l'événement de sortie.
pub struct RecordingHotkey {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl RecordingHotkey {
    /// Pose Ctrl + Maj + R et appelle `on_press` à chaque appui (sans répétition si la touche reste
    /// enfoncée). Renvoie la raison de l'échec si une autre application détient déjà le raccourci.
    pub fn start(on_press: impl Fn() + Send + 'static) -> std::result::Result<Self, String> {
        let (ready_sender, ready_receiver) = mpsc::channel();
        let thread = thread::spawn(move || run(&ready_sender, &on_press));
        match ready_receiver.recv() {
            Ok(Ok(thread_id)) => Ok(Self {
                thread_id,
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(reason)) => {
                let _ = thread.join();
                Err(reason)
            }
            Err(_) => Err("le fil du raccourci s'est arrêté avant d'être prêt".to_string()),
        }
    }

    /// Demande au fil de quitter sa boucle (il retire alors le raccourci) et l'attend. Sans effet au
    /// 2e appel.
    pub fn stop(&self) {
        let thread = self.thread.lock().ok().and_then(|mut slot| slot.take());
        if let Some(thread) = thread {
            // SAFETY : appel Win32 sans pointeur ; le fil visé existe tant qu'on ne l'a pas attendu.
            let _ = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let _ = thread.join();
        }
    }
}

impl Drop for RecordingHotkey {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Corps du fil : pose le raccourci, dit au fil appelant s'il est prêt, puis lit les messages.
fn run(ready: &mpsc::Sender<std::result::Result<u32, String>>, on_press: &impl Fn()) {
    // La file de messages doit exister avant la pose : `WM_HOTKEY` y sera posté.
    let thread_id = thread_id_with_queue();
    // SAFETY : sans fenêtre (`None`), le raccourci est lié à ce fil, qui le retire plus bas.
    let registered = unsafe {
        RegisterHotKey(
            None,
            HOTKEY_ID,
            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
            KEY_R,
        )
    };
    if let Err(error) = registered {
        let _ = ready.send(Err(error.to_string()));
        return;
    }
    let _ = ready.send(Ok(thread_id));
    listen(on_press);
    // SAFETY : raccourci posé par ce fil, retiré une seule fois, ici.
    let _ = unsafe { UnregisterHotKey(None, HOTKEY_ID) };
}

/// Lit les messages jusqu'à `WM_QUIT` ; chaque `WM_HOTKEY` de notre raccourci appelle `on_press`.
fn listen(on_press: &impl Fn()) {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` renvoie 0 sur `WM_QUIT`.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        if message.message == WM_HOTKEY && message.wParam.0 == HOTKEY_ID as usize {
            on_press();
        }
    }
}
