// Raccourcis globaux (`RegisterHotKey`), quelle que soit l'application au premier plan :
// Ctrl + Maj + R démarre ou arrête l'enregistrement, Ctrl + Maj + S allume ou éteint le projecteur. Windows poste `WM_HOTKEY` dans la file du fil qui a posé le
// raccourci : ce fil a donc sa propre boucle de messages, qui ne fait rien d'autre que réveiller
// l'action reçue (elle part aussitôt sur un autre fil : cette boucle n'est jamais bloquée).
// Contrairement à un hook, le raccourci n'écoute que ses combinaisons : aucune autre touche n'est vue.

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

/// Identifiants des raccourcis, propres à ce fil.
const RECORDING_ID: i32 = 1;
const SPOTLIGHT_ID: i32 = 2;
/// Codes de touche virtuels des lettres R et S.
const KEY_R: u32 = 0x52;
const KEY_S: u32 = 0x53;

/// Ce que le fil dit quand il est prêt : son identifiant, et si Ctrl + Maj + S a pu être posé.
struct Ready {
    thread_id: u32,
    has_spotlight: bool,
}

/// Raccourci en marche, dans son propre fil. `stop` (ou la destruction de l'objet) retire le
/// raccourci et attend le fil. Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, d'où
/// l'arrêt explicite sur l'événement de sortie.
pub struct RecordingHotkey {
    thread_id: u32,
    has_spotlight: bool,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl RecordingHotkey {
    /// Pose Ctrl + Maj + R et Ctrl + Maj + S ; appelle `on_recording` ou `on_spotlight` à chaque appui
    /// (sans répétition si la touche reste enfoncée). Renvoie la raison de l'échec si une autre
    /// application détient déjà Ctrl + Maj + R. Ctrl + Maj + S déjà pris n'est pas une erreur :
    /// `has_spotlight` le dit, et l'enregistrement reste pilotable.
    pub fn start(
        on_recording: impl Fn() + Send + 'static,
        on_spotlight: impl Fn() + Send + 'static,
    ) -> std::result::Result<Self, String> {
        let (ready_sender, ready_receiver) = mpsc::channel();
        let thread = thread::spawn(move || run(&ready_sender, &on_recording, &on_spotlight));
        match ready_receiver.recv() {
            Ok(Ok(ready)) => Ok(Self {
                thread_id: ready.thread_id,
                has_spotlight: ready.has_spotlight,
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(reason)) => {
                let _ = thread.join();
                Err(reason)
            }
            Err(_) => Err("le fil du raccourci s'est arrêté avant d'être prêt".to_string()),
        }
    }

    /// Ctrl + Maj + S a-t-il pu être posé ?
    pub fn has_spotlight(&self) -> bool {
        self.has_spotlight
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

/// Corps du fil : pose les raccourcis, dit au fil appelant s'ils sont prêts, puis lit les messages.
fn run(
    ready: &mpsc::Sender<std::result::Result<Ready, String>>,
    on_recording: &impl Fn(),
    on_spotlight: &impl Fn(),
) {
    // La file de messages doit exister avant la pose : `WM_HOTKEY` y sera posté.
    let thread_id = thread_id_with_queue();
    if let Err(reason) = register(RECORDING_ID, KEY_R) {
        let _ = ready.send(Err(reason));
        return;
    }
    // Le projecteur pris ailleurs ne doit jamais empêcher l'enregistrement.
    let has_spotlight = register(SPOTLIGHT_ID, KEY_S).is_ok();
    let _ = ready.send(Ok(Ready {
        thread_id,
        has_spotlight,
    }));
    listen(on_recording, on_spotlight);
    // SAFETY : raccourcis posés par ce fil, retirés une seule fois, ici (le 2e peut ne pas exister).
    unsafe {
        let _ = UnregisterHotKey(None, RECORDING_ID);
        let _ = UnregisterHotKey(None, SPOTLIGHT_ID);
    }
}

/// Pose Ctrl + Maj + `key` sous l'identifiant `id`.
fn register(id: i32, key: u32) -> std::result::Result<(), String> {
    // SAFETY : sans fenêtre (`None`), le raccourci est lié à ce fil, qui le retire à la fin.
    unsafe { RegisterHotKey(None, id, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, key) }
        .map_err(|error| error.to_string())
}

/// Lit les messages jusqu'à `WM_QUIT` ; chaque `WM_HOTKEY` d'un de nos raccourcis appelle son action.
fn listen(on_recording: &impl Fn(), on_spotlight: &impl Fn()) {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` renvoie 0 sur `WM_QUIT`.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        if message.message != WM_HOTKEY {
            continue;
        }
        match message.wParam.0 as i32 {
            RECORDING_ID => on_recording(),
            SPOTLIGHT_ID => on_spotlight(),
            _ => {}
        }
    }
}
