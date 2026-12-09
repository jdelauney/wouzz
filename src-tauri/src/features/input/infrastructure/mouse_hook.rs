// Hook souris bas niveau (WH_MOUSE_LL) : transmet chaque appui du bouton gauche ou droit au calque.
// Relâchements, déplacements, molette et autres boutons sont ignorés (un glisser = une seule onde),
// sauf la molette : avec Ctrl + Maj pendant le zoom en direct, elle règle le grossissement ; pendant le
// maintien du raccourci d'annotation, elle choisit la forme (et prime sur le zoom).
// Windows attend la réponse du hook avant de livrer le clic : passé son délai, il retire le hook
// en silence. Le hook ne fait donc AUCUN travail : un envoi non bloquant dans un canal, puis
// `CallNextHookEx` aussitôt. Un clic n'est jamais modifié ; il n'est retenu que pendant le zoom en direct
// (le clic qui arrête le zoom, appui et relâchement, n'atteint pas l'application).

use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, MSLLHOOKSTRUCT, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP,
};
use windows::core::Result;

use super::hook_thread::{run_message_loop, thread_id_with_queue};
use super::keyboard_layout::is_held;
use crate::features::input::{ClickButton, ClickEvent};
use crate::features::overlay::AnnotationsState;
use crate::features::zoom::{HeldButton, LiveZoomState};

/// Canal vers le calque. Le hook n'a pas de contexte à lui : le canal est donc global au processus.
static CLICK_SENDER: OnceLock<Sender<ClickEvent>> = OnceLock::new();

/// Annotations : pendant le maintien de Ctrl + Maj + D, les appuis tracent et n'animent rien (même
/// raison : le hook n'a pas de contexte). Lecture d'un booléen atomique, ni verrou ni attente.
static ANNOTATIONS: OnceLock<AnnotationsState> = OnceLock::new();

/// Zoom en direct : pendant le zoom, un clic l'arrête et n'est pas transmis (même raison : pas de contexte).
static ZOOM: OnceLock<LiveZoomState> = OnceLock::new();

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
    /// `annotations` dit si le créateur dessine : les appuis ne sont alors pas publiés.
    /// `zoom` dit si le zoom en direct est actif : le clic qui l'arrête est retenu.
    pub fn start(
        clicks: Sender<ClickEvent>,
        annotations: AnnotationsState,
        zoom: LiveZoomState,
    ) -> std::result::Result<Self, String> {
        CLICK_SENDER
            .set(clicks)
            .map_err(|_| "le hook souris est déjà démarré".to_string())?;
        let _ = ANNOTATIONS.set(annotations);
        let _ = ZOOM.set(zoom);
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

/// Appelée par Windows à chaque événement souris, avant sa livraison à l'application visée.
unsafe extern "system" fn hook_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let message = wparam.0 as u32;
        // L'annotation passe avant le zoom : Ctrl + Maj sont aussi les touches du zoom à la molette.
        if annotation_takes_wheel(message, lparam)
            || zoom_keeps(message)
            || zoom_takes_wheel(message, lparam)
        {
            // Un résultat non nul retient l'événement : l'application ne le reçoit pas.
            return LRESULT(1);
        }
        if !is_drawing()
            && let Some(button) = pressed_button(message)
        {
            // SAFETY : pour WH_MOUSE_LL et HC_ACTION, `lparam` pointe sur une `MSLLHOOKSTRUCT`
            // valide pendant cet appel.
            let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
            publish_press(button, info.pt.x, info.pt.y);
        }
    }
    // SAFETY : on transmet tels quels les paramètres reçus, sans hook précédent à désigner.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Pendant le zoom, l'appui d'un bouton arrête le zoom et est retenu, son relâchement aussi : le clic
/// part vers l'élément non grossi, pas vers celui que le créateur vise. Lecture d'atomiques seulement.
fn zoom_keeps(message: u32) -> bool {
    let Some(zoom) = ZOOM.get() else {
        return false;
    };
    match zoom_button_event(message) {
        Some((button, true)) => zoom.swallow_press(button),
        Some((button, false)) => zoom.swallow_release(button),
        None => false,
    }
}

/// Zoom actif, molette avec Ctrl + Maj maintenus : elle règle le grossissement et n'atteint pas
/// l'application (la page ne défile pas). Sinon rien n'est retenu. Les touches ne sont lues qu'une
/// fois le zoom actif ; aucun verrou, aucune attente.
fn zoom_takes_wheel(message: u32, lparam: LPARAM) -> bool {
    if message != WM_MOUSEWHEEL {
        return false;
    }
    let Some(zoom) = ZOOM.get() else {
        return false;
    };
    if !keeps_wheel(zoom.is_on(), || is_held(VK_CONTROL) && is_held(VK_SHIFT)) {
        return false;
    }
    // SAFETY : pour WH_MOUSE_LL et HC_ACTION, `lparam` pointe sur une `MSLLHOOKSTRUCT` valide
    // pendant cet appel.
    let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
    zoom.apply_wheel(wheel_delta(info.mouseData));
    true
}

/// Pendant le maintien du raccourci d'annotation, la molette choisit la forme et n'atteint pas l'application
/// (la page ne défile pas). Hors maintien, rien n'est retenu. Lecture d'atomiques seulement.
fn annotation_takes_wheel(message: u32, lparam: LPARAM) -> bool {
    if message != WM_MOUSEWHEEL {
        return false;
    }
    let Some(annotations) = ANNOTATIONS.get() else {
        return false;
    };
    // SAFETY : pour WH_MOUSE_LL et HC_ACTION, `lparam` pointe sur une `MSLLHOOKSTRUCT` valide
    // pendant cet appel.
    let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
    annotations.take_wheel(wheel_delta(info.mouseData))
}

/// Règle de retenue de la molette : seulement zoom actif et raccourci tenu (lu en dernier).
fn keeps_wheel(zoom_is_on: bool, shortcut_is_held: impl FnOnce() -> bool) -> bool {
    zoom_is_on && shortcut_is_held()
}

/// Mouvement de la molette : le mot haut de `mouseData`, signé (positif : vers l'avant).
fn wheel_delta(mouse_data: u32) -> i32 {
    i32::from((mouse_data >> 16) as u16 as i16)
}

/// Bouton et sens (`true` : appui) d'un message gauche, droit ou milieu ; rien pour le reste
/// (déplacement, molette, boutons latéraux).
fn zoom_button_event(message: u32) -> Option<(HeldButton, bool)> {
    match message {
        WM_LBUTTONDOWN => Some((HeldButton::Left, true)),
        WM_LBUTTONUP => Some((HeldButton::Left, false)),
        WM_RBUTTONDOWN => Some((HeldButton::Right, true)),
        WM_RBUTTONUP => Some((HeldButton::Right, false)),
        WM_MBUTTONDOWN => Some((HeldButton::Middle, true)),
        WM_MBUTTONUP => Some((HeldButton::Middle, false)),
        _ => None,
    }
}

/// Le créateur dessine (Ctrl + Maj + D maintenu) : ses appuis ne sont pas des clics à marquer.
fn is_drawing() -> bool {
    ANNOTATIONS.get().is_some_and(AnnotationsState::is_holding)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_is_kept_only_with_the_zoom_on_and_the_shortcut_held() {
        assert!(keeps_wheel(true, || true));
        assert!(!keeps_wheel(true, || false));
        assert!(!keeps_wheel(false, || true));
    }

    #[test]
    fn the_keys_are_not_read_when_the_zoom_is_off() {
        assert!(!keeps_wheel(false, || panic!(
            "lecture inutile des touches"
        )));
    }

    #[test]
    fn the_wheel_delta_is_the_signed_high_word() {
        assert_eq!(wheel_delta(120 << 16), 120);
        assert_eq!(wheel_delta((-120i16 as u16 as u32) << 16), -120);
        assert_eq!(wheel_delta(0), 0);
    }
}
