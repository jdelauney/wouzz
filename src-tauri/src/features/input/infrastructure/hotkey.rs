// Raccourcis globaux (`RegisterHotKey`), quelle que soit l'application au premier plan : un par action
// de Wouzz (`ShortcutAction`), posés d'après la table `ShortcutMap` (US-018). D'origine : Ctrl + Maj + R
// démarre ou arrête l'enregistrement, S allume le projecteur, G le zoom en direct, D (maintenu) fait
// dessiner la souris (seul l'appui est vu ici, le relâchement est lu par le calque).
// Windows poste `WM_HOTKEY` dans la file du fil qui a posé le raccourci : ce fil a donc sa propre boucle
// de messages. Les autres fils lui parlent par message (une commande dans une boîte aux lettres, puis un
// réveil) : poser une nouvelle table, suspendre les raccourcis pendant la capture d'un raccourci,
// les reposer. L'action reçue part aussitôt (jamais de verrou long ni d'attente dans cette boucle).
// Contrairement à un hook, le raccourci n'écoute que ses combinaisons : aucune autre touche n'est vue.

use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, MSG, PostThreadMessageW, WM_APP, WM_HOTKEY, WM_QUIT, WM_TIMER,
};

use super::hook_thread::thread_id_with_queue;
use super::hotkey_table::{Command, Table, action_of, posed_of, register_all, unregister_all};
use crate::features::input::domain::shortcut::{ShortcutAction, ShortcutMap};

/// Message de réveil : une commande attend dans la boîte aux lettres.
const WAKE: u32 = WM_APP + 1;
/// Attente maximale de la réponse du fil à une nouvelle table (jamais sur le fil principal).
const REPLY_LIMIT: Duration = Duration::from_secs(3);

/// Ce que le fil dit quand il est prêt : son identifiant, et l'état de chaque raccourci.
struct Ready {
    thread_id: u32,
    status: HotkeyStatus,
}

/// État de chaque raccourci après la pose : `Err` porte la raison (souvent « déjà pris »).
#[derive(Debug)]
pub struct HotkeyStatus {
    results: Vec<(ShortcutAction, Result<(), String>)>,
}

impl HotkeyStatus {
    /// Les raccourcis qui n'ont pas pu être posés, avec la raison technique (pour le journal).
    pub fn failures(&self) -> impl Iterator<Item = (ShortcutAction, &str)> {
        self.results
            .iter()
            .filter_map(|(action, result)| result.as_ref().err().map(|why| (*action, why.as_str())))
    }

    pub fn is_ok(&self, action: ShortcutAction) -> bool {
        self.results
            .iter()
            .any(|(other, result)| *other == action && result.is_ok())
    }

    fn failed_before_ready(reason: &str) -> Self {
        let results = ShortcutAction::ALL
            .into_iter()
            .map(|action| (action, Err(reason.to_string())))
            .collect();
        Self { results }
    }
}

/// Pourquoi une nouvelle table n'a pas été posée (l'ancienne reste en place).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyError {
    /// Windows a refusé ce raccourci (pris par une autre application).
    Refused(ShortcutAction),
    /// Le fil des raccourcis ne répond pas.
    Unreachable,
}

/// Raccourcis globaux en marche, dans leur propre fil. `stop` (ou la destruction de l'objet) retire
/// les raccourcis et attend le fil. Tauri quitte par `std::process::exit` : `Drop` ne tourne pas,
/// d'où l'arrêt explicite sur l'événement de sortie.
pub struct GlobalHotkeys {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
    commands: Sender<Command>,
}

impl GlobalHotkeys {
    /// Pose les raccourcis de la table ; appelle `on_action` à chaque appui (sans répétition si la
    /// touche reste enfoncée). Un raccourci pris par une autre application n'empêche pas les autres :
    /// `HotkeyStatus` dit l'état de chacun. Le fil reste en marche même si aucun n'est posé : le
    /// créateur peut en attribuer un autre.
    pub fn start(
        table: ShortcutMap,
        on_action: impl Fn(ShortcutAction) + Send + 'static,
    ) -> (Option<Self>, HotkeyStatus) {
        let (ready_sender, ready_receiver) = mpsc::channel();
        let (commands, inbox) = mpsc::channel();
        let thread = thread::spawn(move || run(&ready_sender, table, &inbox, &on_action));
        let Ok(ready) = ready_receiver.recv() else {
            let reason = "le fil des raccourcis s'est arrêté avant d'être prêt";
            return (None, HotkeyStatus::failed_before_ready(reason));
        };
        let hotkeys = Self {
            thread_id: ready.thread_id,
            thread: Mutex::new(Some(thread)),
            commands,
        };
        (Some(hotkeys), ready.status)
    }

    /// Pose cette table à la place de l'actuelle. Si Windows en refuse un raccourci, l'ancienne table
    /// est reposée et l'action fautive est nommée. Rend les actions posées dans Windows. Attend la
    /// réponse du fil : à ne pas appeler depuis le fil principal.
    pub fn apply(&self, table: ShortcutMap) -> Result<Vec<ShortcutAction>, ApplyError> {
        let (reply, answer) = mpsc::channel();
        if !self.send(Command::Apply(table, reply)) {
            return Err(ApplyError::Unreachable);
        }
        match answer.recv_timeout(REPLY_LIMIT) {
            Ok(Ok(posed)) => Ok(posed),
            Ok(Err(action)) => Err(ApplyError::Refused(action)),
            Err(_) => Err(ApplyError::Unreachable),
        }
    }

    /// Retire tous les raccourcis le temps d'une capture ; ils reviennent par `resume`, par la pose
    /// d'une table, ou d'office après `CAPTURE_LIMIT_MS`. Rend la main aussitôt.
    pub fn suspend(&self) {
        self.send(Command::Suspend);
    }

    /// Repose les raccourcis retirés par `suspend` ; sans effet s'ils sont en place. Rend la main aussitôt.
    pub fn resume(&self) {
        self.send(Command::Resume);
    }

    fn send(&self, command: Command) -> bool {
        let is_running = self.thread.lock().is_ok_and(|slot| slot.is_some());
        // SAFETY : appel Win32 sans pointeur ; un fil disparu se dit par une erreur, sans effet.
        is_running
            && self.commands.send(command).is_ok()
            && unsafe { PostThreadMessageW(self.thread_id, WAKE, WPARAM(0), LPARAM(0)) }.is_ok()
    }

    /// Demande au fil de quitter sa boucle (il retire alors les raccourcis) et l'attend. Sans effet au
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

/// Corps du fil : pose les raccourcis, dit au fil appelant lesquels sont prêts, puis lit les messages
/// jusqu'à l'arrêt.
fn run(
    ready: &Sender<Ready>,
    table: ShortcutMap,
    inbox: &Receiver<Command>,
    on_action: &impl Fn(ShortcutAction),
) {
    // La file de messages doit exister avant la pose : `WM_HOTKEY` y sera posté.
    let thread_id = thread_id_with_queue();
    let results = register_all(&table);
    // Les actions posées au lancement : la table les garde pour refuser un changement qui les touche.
    let posed = posed_of(&results);
    let status = HotkeyStatus { results };
    let _ = ready.send(Ready { thread_id, status });
    let mut state = Table::new(table, posed);
    listen(&mut state, inbox, on_action);
    state.end_capture();
    unregister_all();
}

/// Lit les messages jusqu'à `WM_QUIT` : un `WM_HOTKEY` appelle son action, un réveil traite les
/// commandes, le minuteur d'une capture oubliée reprend les raccourcis.
fn listen(state: &mut Table, inbox: &Receiver<Command>, on_action: &impl Fn(ShortcutAction)) {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; `GetMessageW` renvoie 0 sur `WM_QUIT`.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        match message.message {
            WM_HOTKEY => {
                if let Some(action) = action_of(message.wParam.0 as i32) {
                    on_action(action);
                }
            }
            WAKE => {
                while let Ok(command) = inbox.try_recv() {
                    state.handle(command);
                }
            }
            WM_TIMER if state.timer != 0 && message.wParam.0 == state.timer => state.resume(),
            _ => {}
        }
    }
}
