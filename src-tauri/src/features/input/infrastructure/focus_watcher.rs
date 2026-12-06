// Suivi du champ qui a le focus, par UI Automation : dit si c'est un champ de mot de passe.
// Tout se passe sur un fil à part (COM multi-fil : un appel UI Automation ne traite aucun message
// en attendant, donc aucun rappel ne s'imbrique), avec sa boucle de messages : un hook d'événement Windows
// (`EVENT_OBJECT_FOCUS`) prévient à chaque changement de focus, le fil passe l'état à « inconnu »
// AVANT de relire le champ, puis publie le résultat dans une variable atomique que le hook clavier
// lit sans verrou. Le hook clavier n'appelle jamais UI Automation (un appel peut durer plus que le
// délai que Windows lui accorde).
// Pourquoi pas l'abonnement UI Automation : il demande la macro `implement`, donc la crate
// `windows-core` en dépendance directe (hors de la pile). Une relève lente rattrape un événement
// manqué.
//
// SÉCURITÉ : on ne lit que la propriété « mot de passe » du champ, jamais sa valeur, son nom ni
// son contenu ; rien n'est journalisé ni gardé. Erreur, élément nul ou propriété illisible :
// l'état devient « inconnu », donc rien ne s'affiche.

use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, HWINEVENTHOOK, IUIAutomation, IUIAutomationElement, SetWinEventHook,
    UnhookWinEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_OBJECT_FOCUS, GetMessageW, KillTimer, MSG, PostThreadMessageW,
    SetTimer, TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_QUIT,
};
use windows::core::Result;

use super::hook_thread::thread_id_with_queue;
use crate::features::input::domain::field_state::{FieldState, SharedFieldState};

/// Relève de secours : rattrape un événement de focus manqué, et fournit la relecture du champ que
/// le texte tapé attend pour s'afficher (une relecture commencée au moins 150 ms après l'appui).
/// 100 ms garde l'affichage de la frappe vif (150 à 250 ms de retard) pour une lecture UI
/// Automation légère.
const SAFETY_POLL_MS: u32 = 100;

/// Ce que les rappels Windows utilisent : ils n'ont pas de contexte à eux, mais ils s'exécutent
/// tous sur le fil du suivi, d'où un `thread_local` plutôt qu'une variable globale partagée.
struct WatchContext {
    automation: IUIAutomation,
    state: SharedFieldState,
}

thread_local! {
    static CONTEXT: RefCell<Option<WatchContext>> = const { RefCell::new(None) };
}

/// Suivi du focus en marche, sur son propre fil. `stop` (ou la destruction de l'objet) arrête la
/// boucle de messages et attend le fil ; Tauri quitte sans `Drop`, d'où l'arrêt explicite.
pub struct UiaFocusWatcher {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl UiaFocusWatcher {
    /// Démarre le suivi et publie l'état du champ dans `state`. Renvoie la raison de l'échec
    /// si le suivi ne démarre pas : l'état reste alors « inconnu » (rien ne s'affiche).
    pub fn start(state: SharedFieldState) -> std::result::Result<Self, String> {
        let (ready_sender, ready_receiver) = mpsc::channel();
        let thread = thread::spawn(move || run(state, &ready_sender));
        match ready_receiver.recv() {
            Ok(Ok(thread_id)) => Ok(Self {
                thread_id,
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(reason)) => {
                let _ = thread.join();
                Err(reason)
            }
            Err(_) => Err("le fil du suivi du focus s'est arrêté avant d'être prêt".to_string()),
        }
    }

    /// Demande au fil de quitter sa boucle (il retire alors ses hooks) et l'attend. Sans effet au 2e appel.
    pub fn stop(&self) {
        let thread = self.thread.lock().ok().and_then(|mut slot| slot.take());
        if let Some(thread) = thread {
            // SAFETY : appel Win32 sans pointeur ; le fil visé existe tant qu'on ne l'a pas attendu.
            let _ = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let _ = thread.join();
        }
    }
}

impl Drop for UiaFocusWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Corps du fil : COM, UI Automation, hooks, première lecture, puis boucle de messages.
fn run(state: SharedFieldState, ready: &Sender<std::result::Result<u32, String>>) {
    // SAFETY : appel COM sans pointeur ; apparié avec `CoUninitialize` sur ce même fil.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if com.is_err() {
        let _ = ready.send(Err("COM n'a pas pu démarrer".to_string()));
        return;
    }
    match create_automation() {
        Ok(automation) => {
            CONTEXT.with(|slot| *slot.borrow_mut() = Some(WatchContext { automation, state }));
            watch(ready);
            CONTEXT.with(|slot| slot.borrow_mut().take());
        }
        Err(error) => {
            let _ = ready.send(Err(error.to_string()));
        }
    }
    // SAFETY : appariement du `CoInitializeEx` réussi plus haut ; le contexte COM est relâché.
    unsafe { CoUninitialize() };
}

/// Pose le hook de focus et la relève de secours, lit le champ actuel, dit « prêt », puis pompe
/// les messages (sans eux, Windows ne livre jamais l'événement) jusqu'à `WM_QUIT`.
fn watch(ready: &Sender<std::result::Result<u32, String>>) {
    // SAFETY : le rappel est une fonction statique ; `OUTOFCONTEXT` le fait appeler depuis la
    // boucle de messages de ce fil, sans DLL injectée ; les événements de Wouzz sont ignorés.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_OBJECT_FOCUS,
            EVENT_OBJECT_FOCUS,
            None,
            Some(on_focus_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if hook.is_invalid() {
        let _ = ready.send(Err("le hook d'événements de focus a été refusé".to_string()));
        return;
    }
    // SAFETY : minuteur de fil (sans fenêtre) dont le rappel est une fonction statique.
    let timer = unsafe { SetTimer(None, 0, SAFETY_POLL_MS, Some(on_safety_timer)) };
    publish_current_field();
    let _ = ready.send(Ok(thread_id_with_queue()));
    run_dispatch_loop();
    release(hook, timer);
}

/// Pompe les messages ET les distribue : c'est `DispatchMessageW` qui appelle le minuteur de secours
/// et le hook d'événements de focus (`WINEVENT_OUTOFCONTEXT`). Sans elle, ces rappels ne tournent
/// jamais. S'arrête au `WM_QUIT` (valeur 0) ou sur erreur (valeur -1).
fn run_dispatch_loop() {
    let mut message = MSG::default();
    loop {
        // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` le remplit.
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if result.0 <= 0 {
            return;
        }
        // SAFETY : `message` vient d'être rempli par `GetMessageW` ; ces appels ne lisent que lui.
        let _ = unsafe { TranslateMessage(&message) };
        let _ = unsafe { DispatchMessageW(&message) };
    }
}

fn release(hook: HWINEVENTHOOK, timer: usize) {
    // SAFETY : `hook` et `timer` ont été posés par ce fil et ne sont retirés qu'ici.
    unsafe {
        let _ = UnhookWinEvent(hook);
        if timer != 0 {
            let _ = KillTimer(None, timer);
        }
    }
}

/// Focus changé : l'état devient « inconnu » TOUT DE SUITE (aucune touche ne passe pendant la
/// relecture), puis le champ est relu et son état publié.
unsafe extern "system" fn on_focus_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _window: HWND,
    _object: i32,
    _child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    CONTEXT.with(|slot| {
        if let Some(context) = slot.borrow().as_ref() {
            context.state.focus_changed();
        }
    });
    publish_current_field();
}

unsafe extern "system" fn on_safety_timer(_window: HWND, _message: u32, _id: usize, _time: u32) {
    publish_current_field();
}

/// Relit le champ au focus et publie son état. La relecture est datée par son instant de début :
/// le texte tapé n'est confirmé que par une relecture commencée au moins 150 ms après son appui.
fn publish_current_field() {
    CONTEXT.with(|slot| {
        if let Some(context) = slot.borrow().as_ref() {
            context.state.begin_read();
            let state = read_focused_state(&context.automation);
            context.state.finish_read(state);
        }
    });
}

fn create_automation() -> Result<IUIAutomation> {
    // SAFETY : création d'un objet COM dans le processus, sur un fil où COM est initialisé.
    unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
}

/// Élément au focus absent ou illisible : « inconnu ».
fn read_focused_state(automation: &IUIAutomation) -> FieldState {
    // SAFETY : `automation` est un objet UI Automation valide, utilisé sur le fil qui l'a créé.
    let focused = unsafe { automation.GetFocusedElement() };
    state_of(focused.ok().as_ref())
}

/// Lit la seule propriété « mot de passe » ; élément nul ou lecture en échec : « inconnu ».
fn state_of(element: Option<&IUIAutomationElement>) -> FieldState {
    let Some(element) = element else {
        return FieldState::Unknown;
    };
    // SAFETY : `element` est un élément UI Automation valide ; on ne lit ni valeur ni nom.
    match unsafe { element.CurrentIsPassword() } {
        Ok(is_password) if is_password.as_bool() => FieldState::Password,
        Ok(_) => FieldState::NotPassword,
        Err(_) => FieldState::Unknown,
    }
}
