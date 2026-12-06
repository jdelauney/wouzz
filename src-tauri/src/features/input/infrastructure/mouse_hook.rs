// Hook souris bas niveau (WH_MOUSE_LL) : transmet chaque appui du bouton gauche ou droit au calque.
// Relâchements, déplacements, molette et autres boutons sont ignorés (un glisser = une seule onde).
// Windows attend la réponse du hook avant de livrer le clic : passé son délai, il retire le hook
// en silence. Le hook ne fait donc AUCUN travail : un envoi non bloquant dans un canal, puis
// `CallNextHookEx` aussitôt. Le clic n'est jamais retenu ni modifié.

use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_LBUTTONDOWN,
    WM_QUIT, WM_RBUTTONDOWN,
};
use windows::core::Result;

use crate::features::input::{ClickButton, ClickEvent};

/// Canal vers le calque. Le hook n'a pas de contexte à lui : le canal est donc global au processus.
static CLICK_SENDER: OnceLock<Sender<ClickEvent>> = OnceLock::new();

/// Hook souris en marche, dans son propre fil (le hook appelle la boucle de messages du fil qui l'a
/// posé). `stop` (ou la destruction de l'objet) retire le hook et attend le fil.
/// Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, d'où l'arrêt explicite sur
/// l'événement de sortie.
pub struct MouseHook {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl MouseHook {
    /// Pose le hook et publie chaque appui gauche ou droit sur `clicks`.
    /// Renvoie la raison de l'échec si Windows refuse le hook ou si un hook existe déjà.
    pub fn start(clicks: Sender<ClickEvent>) -> std::result::Result<Self, String> {
        CLICK_SENDER
            .set(clicks)
            .map_err(|_| "le hook souris est déjà démarré".to_string())?;
        let (ready_sender, ready_receiver) = mpsc::channel();
        let thread = thread::spawn(move || run(&ready_sender));
        match ready_receiver.recv() {
            Ok(Ok(thread_id)) => Ok(Self {
                thread_id,
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(reason)) => {
                let _ = thread.join();
                Err(reason)
            }
            Err(_) => Err("le fil du hook souris s'est arrêté avant d'être prêt".to_string()),
        }
    }

    /// Demande au fil de quitter sa boucle (il retire alors le hook) et l'attend. Sans effet au 2e appel.
    pub fn stop(&self) {
        let thread = self.thread.lock().ok().and_then(|mut slot| slot.take());
        if let Some(thread) = thread {
            // SAFETY : appel Win32 sans pointeur ; le fil visé existe tant qu'on ne l'a pas attendu.
            let _ = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let _ = thread.join();
        }
    }
}

impl Drop for MouseHook {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Corps du fil : pose le hook, dit au fil appelant s'il est prêt, puis fait tourner les messages.
fn run(ready: &mpsc::Sender<std::result::Result<u32, String>>) {
    // Les positions du hook sont en pixels réels de chaque écran seulement si le fil connaît l'échelle.
    // SAFETY : réglage du fil courant, sans pointeur.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    match install_hook() {
        Ok(hook) => {
            let _ = ready.send(Ok(thread_id_with_queue()));
            run_message_loop();
            // SAFETY : `hook` a été posé par ce fil et n'est retiré qu'ici.
            let _ = unsafe { UnhookWindowsHookEx(hook) };
        }
        Err(error) => {
            let _ = ready.send(Err(error.to_string()));
        }
    }
}

fn install_hook() -> Result<windows::Win32::UI::WindowsAndMessaging::HHOOK> {
    // SAFETY : la procédure est une fonction statique ; un hook global bas niveau n'a pas de DLL
    // (`hmod` vide) et `0` le rend global.
    unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(hook_procedure), None, 0) }
}

/// Crée la file de messages du fil (sans elle, `PostThreadMessageW` échouerait) et renvoie son numéro.
fn thread_id_with_queue() -> u32 {
    let mut message = MSG::default();
    // SAFETY : `message` vit jusqu'au retour ; `PM_NOREMOVE` ne retire rien, il crée la file.
    let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };
    // SAFETY : appel Win32 sans paramètre.
    unsafe { GetCurrentThreadId() }
}

/// Windows appelle la procédure du hook depuis cette boucle : elle doit tourner sans relâche.
fn run_message_loop() {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` renvoie 0 sur `WM_QUIT`.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {}
}

/// Appelée par Windows à chaque événement souris, avant sa livraison à l'application visée.
unsafe extern "system" fn hook_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && let Some(button) = pressed_button(wparam.0 as u32)
    {
        // SAFETY : pour WH_MOUSE_LL et HC_ACTION, `lparam` pointe sur une `MSLLHOOKSTRUCT`
        // valide pendant cet appel.
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        publish_press(button, info.pt.x, info.pt.y);
    }
    // SAFETY : on transmet tels quels les paramètres reçus, sans hook précédent à désigner.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Bouton dont c'est l'appui (messages `WM_LBUTTONDOWN` / `WM_RBUTTONDOWN`), sinon rien.
fn pressed_button(message: u32) -> Option<ClickButton> {
    match message {
        WM_LBUTTONDOWN => Some(ClickButton::Left),
        WM_RBUTTONDOWN => Some(ClickButton::Right),
        _ => None,
    }
}

/// Envoi non bloquant : si le calque est arrêté, l'événement est simplement perdu.
fn publish_press(button: ClickButton, x: i32, y: i32) {
    if let Some(sender) = CLICK_SENDER.get() {
        let _ = sender.send(ClickEvent {
            button,
            x,
            y,
            at: Instant::now(),
        });
    }
}
