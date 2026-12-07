// Raccourcis globaux (`RegisterHotKey`), quelle que soit l'application au premier plan :
// Ctrl + Maj + R démarre ou arrête l'enregistrement, Ctrl + Maj + S allume ou éteint le projecteur,
// Ctrl + Maj + G allume ou éteint le zoom en direct,
// Ctrl + Maj + D (maintenu) fait dessiner la souris : seul l'appui est vu ici, le relâchement est lu
// par le calque.
// Windows poste `WM_HOTKEY` dans la file du fil qui a posé le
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
const ANNOTATION_ID: i32 = 3;
const ZOOM_ID: i32 = 4;
/// Codes de touche virtuels des lettres R, S, D et G.
const KEY_R: u32 = 0x52;
const KEY_S: u32 = 0x53;
const KEY_D: u32 = 0x44;
const KEY_G: u32 = 0x47;

/// Ce que le fil dit quand il est prêt : son identifiant, et l'état de chaque raccourci.
struct Ready {
    thread_id: u32,
    status: HotkeyStatus,
}

/// État de chaque raccourci après la pose : `Err` porte la raison (souvent « déjà pris »).
#[derive(Debug)]
pub struct HotkeyStatus {
    pub recording: std::result::Result<(), String>,
    pub spotlight: std::result::Result<(), String>,
    pub annotation: std::result::Result<(), String>,
    pub zoom: std::result::Result<(), String>,
}

impl HotkeyStatus {
    fn has_any(&self) -> bool {
        self.recording.is_ok()
            || self.spotlight.is_ok()
            || self.annotation.is_ok()
            || self.zoom.is_ok()
    }

    fn failed_before_ready(reason: String) -> Self {
        Self {
            recording: Err(reason.clone()),
            spotlight: Err(reason.clone()),
            annotation: Err(reason.clone()),
            zoom: Err(reason),
        }
    }
}

/// Raccourcis globaux en marche, dans leur propre fil. `stop` (ou la destruction de l'objet) retire
/// les raccourcis et attend le fil. Tauri quitte par `std::process::exit` : `Drop` ne tourne pas,
/// d'où l'arrêt explicite sur l'événement de sortie.
pub struct GlobalHotkeys {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl GlobalHotkeys {
    /// Pose Ctrl + Maj + R, S, D et G, chacun pour son compte ; appelle `on_recording`, `on_spotlight`,
    /// `on_annotation` ou `on_zoom` à chaque appui (sans répétition si la touche reste enfoncée). Un
    /// raccourci pris par une autre application n'empêche pas l'autre : `HotkeyStatus` dit l'état de
    /// chacun. L'objet n'existe que si au moins un raccourci est posé (sinon il n'y a rien à écouter).
    pub fn start(
        on_recording: impl Fn() + Send + 'static,
        on_spotlight: impl Fn() + Send + 'static,
        on_annotation: impl Fn() + Send + 'static,
        on_zoom: impl Fn() + Send + 'static,
    ) -> (Option<Self>, HotkeyStatus) {
        let (ready_sender, ready_receiver) = mpsc::channel();
        let thread = thread::spawn(move || {
            run(
                &ready_sender,
                &on_recording,
                &on_spotlight,
                &on_annotation,
                &on_zoom,
            )
        });
        let Ok(ready) = ready_receiver.recv() else {
            return (
                None,
                HotkeyStatus::failed_before_ready(
                    "le fil des raccourcis s'est arrêté avant d'être prêt".to_string(),
                ),
            );
        };
        if !ready.status.has_any() {
            let _ = thread.join();
            return (None, ready.status);
        }
        let hotkeys = Self {
            thread_id: ready.thread_id,
            thread: Mutex::new(Some(thread)),
        };
        (Some(hotkeys), ready.status)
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

impl Drop for GlobalHotkeys {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Corps du fil : pose les raccourcis, dit au fil appelant lesquels sont prêts, puis lit les
/// messages (s'il n'en reste aucun, le fil s'arrête aussitôt).
fn run(
    ready: &mpsc::Sender<Ready>,
    on_recording: &impl Fn(),
    on_spotlight: &impl Fn(),
    on_annotation: &impl Fn(),
    on_zoom: &impl Fn(),
) {
    // La file de messages doit exister avant la pose : `WM_HOTKEY` y sera posté.
    let thread_id = thread_id_with_queue();
    let status = HotkeyStatus {
        recording: register(RECORDING_ID, KEY_R),
        spotlight: register(SPOTLIGHT_ID, KEY_S),
        annotation: register(ANNOTATION_ID, KEY_D),
        zoom: register(ZOOM_ID, KEY_G),
    };
    let has_any = status.has_any();
    let _ = ready.send(Ready { thread_id, status });
    if !has_any {
        return;
    }
    listen(on_recording, on_spotlight, on_annotation, on_zoom);
    // SAFETY : raccourcis posés par ce fil, retirés une seule fois, ici (certains peuvent ne pas exister).
    unsafe {
        let _ = UnregisterHotKey(None, RECORDING_ID);
        let _ = UnregisterHotKey(None, SPOTLIGHT_ID);
        let _ = UnregisterHotKey(None, ANNOTATION_ID);
        let _ = UnregisterHotKey(None, ZOOM_ID);
    }
}

/// Pose Ctrl + Maj + `key` sous l'identifiant `id`.
fn register(id: i32, key: u32) -> std::result::Result<(), String> {
    // SAFETY : sans fenêtre (`None`), le raccourci est lié à ce fil, qui le retire à la fin.
    unsafe { RegisterHotKey(None, id, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, key) }
        .map_err(|error| error.to_string())
}

/// Lit les messages jusqu'à `WM_QUIT` ; chaque `WM_HOTKEY` d'un de nos raccourcis appelle son action.
fn listen(
    on_recording: &impl Fn(),
    on_spotlight: &impl Fn(),
    on_annotation: &impl Fn(),
    on_zoom: &impl Fn(),
) {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` renvoie 0 sur `WM_QUIT`.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        if message.message != WM_HOTKEY {
            continue;
        }
        match message.wParam.0 as i32 {
            RECORDING_ID => on_recording(),
            SPOTLIGHT_ID => on_spotlight(),
            ANNOTATION_ID => on_annotation(),
            ZOOM_ID => on_zoom(),
            _ => {}
        }
    }
}
