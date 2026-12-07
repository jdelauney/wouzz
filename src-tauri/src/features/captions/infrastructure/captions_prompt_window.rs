// La fenêtre « captions-prompt » : quand la vidéo n'a pas de `.srt`, « Créer une version sous-titrée »
// demande d'abord « Cette vidéo n'a pas encore de sous-titres. Les générer d'abord ? ». Elle prévient si
// le son du PC a été enregistré (il serait transcrit avec la voix). Son contenu est en React
// (`src/app/captions-prompt/`) ; ce fichier la crée, la protège de la capture et rend un oui ou un non.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; si elle ne peut l'être, elle ne s'ouvre pas et la réponse est « non ».

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::{Manager, State, WindowEvent};

use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::system_context;

pub const CAPTIONS_PROMPT_LABEL: &str = "captions-prompt";
/// Le message donné quand une proposition est déjà ouverte pour une autre vidéo.
pub const ALREADY_OPEN: &str = "Une autre proposition de sous-titres est déjà ouverte.";
/// Pendant l'attente, le drapeau d'abandon (fenêtre de fin fermée, « Annuler ») est relu à ce rythme.
const POLL: Duration = Duration::from_millis(200);

// Une boîte de dialogue : titre, deux lignes de texte, l'avertissement du son du PC et deux boutons.
const CAPTIONS_PROMPT_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(CAPTIONS_PROMPT_LABEL),
    width: 460.0,
    height: 360.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Ce que la page affiche : seulement s'il faut prévenir du son du PC.
#[derive(Clone, Copy, Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PromptState {
    has_pc_sound: bool,
}

/// Une fenêtre ouverte : ce qu'elle dit, et où envoyer la réponse.
struct Session {
    state: PromptState,
    answer: Option<Sender<bool>>,
}

/// Adaptateur Tauri de la proposition. Une copie est gérée par Tauri : les commandes de la fenêtre y
/// trouvent la session en cours.
#[derive(Clone)]
pub struct CaptionsPromptWindow {
    controls: ControlWindows,
    session: Arc<Mutex<Option<Session>>>,
}

impl CaptionsPromptWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            session: Arc::new(Mutex::new(None)),
        }
    }

    fn session(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ouvre la fenêtre et attend le choix : `Ok(true)` si le créateur veut générer les sous-titres.
    /// `abandon` levé (fenêtre de fin fermée, « Annuler ») : la fenêtre se ferme, la réponse est « non ».
    /// Une autre proposition déjà ouverte : `Err` avec le message pour le créateur (rien n'est ouvert).
    /// Bloque jusqu'à la réponse : à appeler hors du fil principal.
    pub fn ask(&self, has_pc_sound: bool, abandon: &AtomicBool) -> Result<bool, String> {
        let (sender, receiver) = mpsc::channel();
        if !open_session(&mut self.session(), sender, has_pc_sound) {
            self.bring_to_front();
            return Err(ALREADY_OPEN.to_string());
        }
        let granted = match self.open_dialog() {
            Ok(()) => wait_for_answer(&receiver, abandon),
            Err(reason) => {
                eprintln!("fenêtre de proposition des sous-titres : {reason}");
                false
            }
        };
        self.end_session();
        Ok(granted)
    }

    fn end_session(&self) {
        self.session().take();
        if let Some(window) = self.controls.app.get_webview_window(CAPTIONS_PROMPT_LABEL) {
            let _ = window.destroy();
        }
    }

    fn open_dialog(&self) -> Result<(), String> {
        let monitor = system_context::screen_under_cursor()
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour la proposition")?;
        let window = self
            .controls
            .open_hidden(&CAPTIONS_PROMPT_WINDOW, &monitor)?;
        // Fermée par un autre moyen (Alt + F4) : vaut « Annuler », jamais une attente sans fin.
        let this = self.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                this.answer(false);
            }
        });
        self.controls
            .show_when_ready(&window, CAPTIONS_PROMPT_LABEL)?;
        window
            .set_focus()
            .map_err(|error| format!("focus de la proposition : {error}"))
    }

    fn bring_to_front(&self) {
        if let Some(window) = self.controls.app.get_webview_window(CAPTIONS_PROMPT_LABEL) {
            let _ = window.set_focus();
        }
    }

    /// Transmet le choix à celui qui attend ; sans fenêtre ouverte, il est ignoré.
    fn answer(&self, granted: bool) {
        if let Some(answer) = self.session().as_mut().and_then(|s| s.answer.take()) {
            let _ = answer.send(granted);
        }
    }
}

/// Une seule fenêtre à la fois : `false` si `slot` tient déjà une proposition (celle-ci reste en place).
fn open_session(slot: &mut Option<Session>, answer: Sender<bool>, has_pc_sound: bool) -> bool {
    if slot.is_some() {
        return false;
    }
    *slot = Some(Session {
        state: PromptState { has_pc_sound },
        answer: Some(answer),
    });
    true
}

/// Attend la réponse, en relisant le drapeau d'abandon ; sans réponse possible, c'est « non ».
fn wait_for_answer(receiver: &Receiver<bool>, abandon: &AtomicBool) -> bool {
    loop {
        match receiver.recv_timeout(POLL) {
            Ok(granted) => return granted,
            Err(RecvTimeoutError::Timeout) if abandon.load(Ordering::Relaxed) => return false,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return false,
        }
    }
}

/// Seule la fenêtre de la proposition peut appeler ces commandes ; son nom vient de Tauri.
fn is_captions_prompt(window: &tauri::Window) -> bool {
    window.label() == CAPTIONS_PROMPT_LABEL
}

/// Ce qu'il faut afficher ; `None` sans fenêtre en cours (ou appel d'une autre fenêtre).
#[tauri::command]
pub fn captions_prompt_state(
    window: tauri::Window,
    prompt: State<'_, CaptionsPromptWindow>,
) -> Option<PromptState> {
    if !is_captions_prompt(&window) {
        return None;
    }
    prompt.session().as_ref().map(|session| session.state)
}

/// « Générer les sous-titres » (`true`) ou « Annuler » (`false`, ou Échap).
#[tauri::command]
pub fn answer_captions_prompt(
    window: tauri::Window,
    generate: bool,
    prompt: State<'_, CaptionsPromptWindow>,
) {
    if is_captions_prompt(&window) {
        prompt.answer(generate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_second_prompt_while_one_is_open() {
        let mut slot = None;
        let (first, _first_answer) = mpsc::channel();
        assert!(open_session(&mut slot, first, false));
        let (second, _second_answer) = mpsc::channel();
        assert!(!open_session(&mut slot, second, true));
        // La première proposition reste en place, avec son propre son du PC.
        assert_eq!(
            slot.map(|s| s.state),
            Some(PromptState {
                has_pc_sound: false
            })
        );
    }
}
