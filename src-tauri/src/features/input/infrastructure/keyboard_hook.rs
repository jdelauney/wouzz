// Hook clavier bas niveau (WH_KEYBOARD_LL) : lit chaque appui de touche, demande aux règles de
// l'affichage des touches s'il faut le montrer, et ne transmet au calque que le texte à afficher.
// Windows attend la réponse du hook avant de livrer la touche : passé son délai, il retire le hook
// en silence. Le hook ne dessine donc rien, ne prend aucun verrou et n'interroge aucune
// application : lecture de la touche, décision par les règles (calcul pur), envoi non bloquant
// dans un canal, puis `CallNextHookEx` aussitôt. La touche n'est jamais modifiée ; une seule
// exception : Échap seul, retenu quand des annotations sont à l'écran (il les efface, l'application
// ne le reçoit pas, ni son relâchement, et il n'est pas affiché non plus). Sans trait, Échap passe à l'application.
// La décision se limite à lire un booléen atomique et à en poser un autre : ni verrou ni attente.
//
// Avec l'option « Afficher aussi la frappe », le hook envoie aussi chaque caractère tapé, avec un
// cliché du focus (`FocusStamp`) : c'est le calque qui attend la confirmation du champ avant de
// l'afficher. Le caractère se lit par `ToUnicodeEx` avec le drapeau « ne pas modifier l'état du
// clavier » : sans lui, l'appel consommerait la touche morte (^, ¨) et casserait les accents de
// l'application. Conséquence : une lettre accentuée par touche morte s'affiche sans accent.
//
// SÉCURITÉ : aucune touche, aucun code de touche ni aucun texte n'est écrit dans un journal, même
// en débogage ; rien n'est gardé, sauf le texte à afficher, en mémoire, le temps de son envoi.

use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN,
};
use windows::core::Result;

use super::hook_thread::{run_message_loop, thread_id_with_queue};
use super::hotkey_table::IN_FORCE;
use super::keyboard_layout::{layout_character, read_held_modifiers, typed_character};
use crate::features::input::KeyEvent;
use crate::features::input::domain::field_state::{FieldState, FocusProbe, SharedFieldState};
use crate::features::input::domain::key_display_rules::{
    KeyDecision, KeyDisplayRules, KeyPress, Modifiers, TypingEdit, TypingPress, is_wouzz_shortcut,
};
use crate::features::input::domain::shortcut::{HeldShortcut, Shortcut};
use crate::features::input::domain::typing_option::TypingOption;
use crate::features::overlay::{AnnotationsState, domain::shape_keys::shape_key_code};

/// Canal vers le calque. Le hook n'a pas de contexte à lui : le canal est donc global au processus.
static KEY_SENDER: OnceLock<Sender<KeyEvent>> = OnceLock::new();

/// État du champ actif, tenu à jour par le suivi du focus (même raison : le hook n'a pas de contexte).
static FOCUS: OnceLock<SharedFieldState> = OnceLock::new();

/// Annotations à l'écran : Échap les efface (même raison : le hook n'a pas de contexte).
static ANNOTATIONS: OnceLock<AnnotationsState> = OnceLock::new();

/// Code virtuel d'Échap.
const VK_ESCAPE: u32 = 0x1B;

/// Option « Afficher aussi la frappe » : lue à chaque touche, changée par le menu de l'icône.
static TYPING: OnceLock<TypingOption> = OnceLock::new();

/// Hook clavier en marche, dans son propre fil (le hook appelle la boucle de messages du fil qui l'a
/// posé). `stop` (ou la destruction de l'objet) retire le hook et attend le fil.
/// Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, d'où l'arrêt explicite sur
/// l'événement de sortie.
pub struct KeyboardHook {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl KeyboardHook {
    /// Pose le hook et publie sur `keys` chaque raccourci ou touche spéciale à afficher.
    /// Renvoie la raison de l'échec si Windows refuse le hook ou si un hook existe déjà.
    /// `focus` dit si le champ actif est un mot de passe : le hook le lit, sans jamais interroger
    /// une application. `typing` dit s'il faut aussi envoyer le texte tapé. `annotations` dit s'il
    /// y a des traits à effacer par Échap.
    pub fn start(
        keys: Sender<KeyEvent>,
        focus: SharedFieldState,
        typing: TypingOption,
        annotations: AnnotationsState,
    ) -> std::result::Result<Self, String> {
        KEY_SENDER
            .set(keys)
            .map_err(|_| "le hook clavier est déjà démarré".to_string())?;
        // Le premier `set` a réussi : les suivants ne peuvent échouer que si `start` est appelé deux fois.
        let _ = FOCUS.set(focus);
        let _ = TYPING.set(typing);
        let _ = ANNOTATIONS.set(annotations);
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
            Err(_) => Err("le fil du hook clavier s'est arrêté avant d'être prêt".to_string()),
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

impl Drop for KeyboardHook {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Corps du fil : pose le hook, dit au fil appelant s'il est prêt, puis fait tourner les messages.
fn run(ready: &mpsc::Sender<std::result::Result<u32, String>>) {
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
    unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_procedure), None, 0) }
}

/// Appelée par Windows à chaque événement clavier, avant sa livraison à l'application visée.
unsafe extern "system" fn hook_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let message = wparam.0 as u32;
        // SAFETY : pour WH_KEYBOARD_LL et HC_ACTION, `lparam` pointe sur une `KBDLLHOOKSTRUCT`
        // valide pendant cet appel.
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let shape_key = shape_key_code(info.vkCode, info.scanCode, info.flags.0);
        if is_kept_for_shape(shape_key, message) {
            return LRESULT(1);
        }
        if is_key_down(message) {
            if is_escape_kept_for_annotations(info.vkCode, message) {
                return LRESULT(1);
            }
            publish_if_shown(info.vkCode, info.scanCode);
        } else if is_kept_escape_release(info.vkCode, message) {
            return LRESULT(1);
        }
    }
    // SAFETY : on transmet tels quels les paramètres reçus, sans hook précédent à désigner.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Seul l'appui est affiché (la répétition automatique en envoie un par répétition) ; le relâchement
/// ne sert qu'à suivre un Échap retenu (voir `is_kept_escape_release`).
fn is_key_down(message: u32) -> bool {
    matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN)
}

/// Les dix chiffres (rangée du haut et pavé) pendant le maintien du raccourci d'annotation : seuls 1 à 6 changent
/// la forme ; l'application ne reçoit ni l'appui ni le relâchement (répétitions comprises). Hors maintien, rien.
fn is_kept_for_shape(virtual_key: u32, message: u32) -> bool {
    let Some(annotations) = ANNOTATIONS.get() else {
        return false;
    };
    let is_press = is_key_down(message);
    // Un appui du pavé (0x60 à 0x69) : Windows envoie juste avant un faux relâchement de Maj, la grâce le couvre.
    annotations.grant_keypad_shift_grace(is_press && (0x60..=0x69).contains(&virtual_key));
    // Un appui se retient si les modificateurs du raccourci sont enfoncés (le calque peut s'être arrêté).
    // La répétition d'un appui retenu suit cet appui, même si une modification a été relâchée entre-temps.
    if is_press
        && !annotations.is_shape_key_kept(virtual_key)
        && !are_shortcut_modifiers_held(annotations.hold_shortcut())
    {
        return false;
    }
    annotations.keep_shape_key(virtual_key, is_press)
}

/// Ctrl, Alt, Maj et Win du raccourci sont enfoncés (ceux qu'il n'a pas ne comptent pas). Gauche et droite
/// comptent tous les deux, comme pour le calque : un Alt droit (AltGr) reste un Alt.
fn are_shortcut_modifiers_held(shortcut: Shortcut) -> bool {
    let held = read_held_modifiers();
    (!shortcut.ctrl || held.left_ctrl || held.right_ctrl)
        && (!shortcut.alt || held.left_alt || held.right_alt)
        && (!shortcut.shift || held.shift)
        && (!shortcut.win || held.win)
}

/// Échap seul (ni Ctrl, ni Alt, ni Maj, ni Win : Ctrl + Échap ouvre le menu Démarrer) avec des traits
/// à l'écran : il demande leur effacement et n'est pas transmis, ni ses répétitions tant qu'il est
/// maintenu. Sans trait, il passe à l'application.
fn is_escape_kept_for_annotations(virtual_key: u32, message: u32) -> bool {
    if virtual_key != VK_ESCAPE || message != WM_KEYDOWN {
        return false;
    }
    let Some(annotations) = ANNOTATIONS.get() else {
        return false;
    };
    if Modifiers::from_held(&read_held_modifiers()) != Modifiers::default() {
        return false;
    }
    annotations.request_clear_if_strokes()
}

/// Le relâchement d'un Échap dont l'appui a été retenu : l'application n'a pas vu l'appui, elle ne
/// reçoit pas non plus le relâchement. Un autre relâchement passe toujours.
fn is_kept_escape_release(virtual_key: u32, message: u32) -> bool {
    virtual_key == VK_ESCAPE
        && message == WM_KEYUP
        && ANNOTATIONS
            .get()
            .is_some_and(AnnotationsState::take_escape_release)
}

/// Décide par les règles, puis envoie sans bloquer : si le calque est arrêté, le texte est perdu.
fn publish_if_shown(virtual_key: u32, scan_code: u32) {
    let Some(sender) = KEY_SENDER.get() else {
        return;
    };
    let modifiers = Modifiers::from_held(&read_held_modifiers());
    let field = current_field_state();
    let edit = typing_edit(virtual_key, scan_code, modifiers, field);
    // Option cochée : Retour arrière corrige le texte tapé, il ne s'affiche pas en plus comme raccourci.
    let is_consumed_by_typing = matches!(edit, Some(TypingEdit::Backspace));
    let press = KeyPress {
        virtual_key,
        modifiers,
        character: layout_character(virtual_key),
        field,
    };
    // Un raccourci de Wouzz agit sans s'afficher : il ne sort jamais dans le bandeau.
    let assigned = IN_FORCE.iter().map(HeldShortcut::get);
    if let KeyDecision::Show(text) = KeyDisplayRules::decide(&press)
        && !is_consumed_by_typing
        && !is_wouzz_shortcut(modifiers, virtual_key, assigned)
    {
        let _ = sender.send(KeyEvent::Shortcut {
            text,
            at: Instant::now(),
        });
    }
    publish_typing(sender, edit);
}

/// Ce que la touche change au texte tapé, seulement si l'option est cochée ; sinon aucun calcul.
fn typing_edit(
    virtual_key: u32,
    scan_code: u32,
    modifiers: Modifiers,
    field: FieldState,
) -> Option<TypingEdit> {
    if !TYPING.get().is_some_and(TypingOption::is_enabled) {
        return None;
    }
    // Dans un champ non confirmé ordinaire, le caractère n'est même pas calculé.
    let typed = field
        .allows_display()
        .then(|| typed_character(virtual_key, scan_code))
        .flatten();
    KeyDisplayRules::decide_typing(&TypingPress {
        virtual_key,
        modifiers,
        typed,
        field,
    })
}

/// Envoie la modification avec le cliché du focus pris maintenant ; sans cliché (champ pas
/// confirmé ordinaire), rien ne part. Le calque attend la confirmation avant d'afficher.
fn publish_typing(sender: &Sender<KeyEvent>, edit: Option<TypingEdit>) {
    let Some(edit) = edit else {
        return;
    };
    let Some(stamp) = FOCUS.get().and_then(SharedFieldState::stamp) else {
        return;
    };
    let _ = sender.send(KeyEvent::Typing {
        edit,
        stamp,
        at: Instant::now(),
    });
}

/// Sans état partagé (démarrage manqué), le champ est « inconnu » : rien ne s'affiche.
fn current_field_state() -> FieldState {
    FOCUS
        .get()
        .map_or(FieldState::Unknown, FocusProbe::field_state)
}
