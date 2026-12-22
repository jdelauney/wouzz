// La fenêtre « export-choice » : ouverte par « Exporter… », elle propose les profils et, quand elle
// existe, la version sous-titrée. Son contenu est en React (`src/app/export-choice/`) ; ce fichier la
// crée, la protège de la capture, la rattache à sa fenêtre de fin et rend le choix du créateur.
//
// Règle du projet : protégée AVANT d'être montrée (`ControlWindows::open_owned_hidden`) ; si elle ne
// peut l'être, elle ne s'ouvre pas et rien n'est exporté. La page n'envoie qu'un identifiant de profil
// et le mot qui désigne la vidéo.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{Manager, State, WindowEvent};

use crate::features::export::domain::export_choice::ExportChoice;
use crate::features::export::domain::export_profile::ExportProfile;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};

pub const EXPORT_CHOICE_LABEL: &str = "export-choice";
const CHOICE_REFUSED: &str = "Ce choix n'est pas disponible. Fermez la fenêtre, puis réessayez.";
/// Pendant l'attente, le drapeau d'abandon (fenêtre de fin fermée) est relu à ce rythme.
const POLL: Duration = Duration::from_millis(200);
const WIDTH: f64 = 560.0;
// La fenêtre est fixe et transparente : sa hauteur contient la carte, avec ou sans le choix de la vidéo.
const HEIGHT: f64 = 580.0;
const HEIGHT_WITH_SOURCE: f64 = 660.0;

/// Ce qu'on demande au créateur : le profil présélectionné, et s'il a une version sous-titrée.
#[derive(Clone, Copy, Debug)]
pub struct ChoiceQuestion {
    pub selected: ExportProfile,
    pub has_subtitled: bool,
}

/// Un profil tel que la page l'affiche.
#[derive(Serialize)]
pub struct ProfileView {
    id: &'static str,
    label: &'static str,
    usage: &'static str,
    effect: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceState {
    profiles: Vec<ProfileView>,
    selected: &'static str,
    has_subtitled: bool,
}

/// Ce que la page envoie en cliquant « Exporter ».
#[derive(Deserialize)]
pub struct ChoiceRequest {
    profile: String,
    source: String,
}

impl ChoiceQuestion {
    fn state(self) -> ChoiceState {
        let profiles = ExportProfile::ALL
            .iter()
            .map(|profile| ProfileView {
                id: profile.id,
                label: profile.label,
                usage: profile.usage,
                effect: profile.effect,
            })
            .collect();
        ChoiceState {
            profiles,
            selected: self.selected.id,
            has_subtitled: self.has_subtitled,
        }
    }
}

/// Une fenêtre ouverte : sa question, et où envoyer la réponse.
struct Session {
    question: ChoiceQuestion,
    answer: Sender<Option<ExportChoice>>,
}

/// Adaptateur Tauri du choix. Une copie est gérée par Tauri : les commandes de la fenêtre y trouvent la
/// session en cours. Une seule à la fois : la place de l'export est prise avant d'ouvrir.
#[derive(Clone)]
pub struct ExportChoiceWindow {
    controls: ControlWindows,
    session: Arc<Mutex<Option<Session>>>,
}

impl ExportChoiceWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            session: Arc::new(Mutex::new(None)),
        }
    }

    fn session(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ouvre la fenêtre rattachée à `owner_label` et attend : `Ok(None)` si le créateur renonce (ou si
    /// `abandon` est levé), `Err` si la fenêtre n'a pas pu s'ouvrir. Bloque : hors du fil principal.
    pub fn ask(
        &self,
        owner_label: &str,
        question: ChoiceQuestion,
        abandon: &AtomicBool,
    ) -> Result<Option<ExportChoice>, String> {
        let (sender, receiver) = mpsc::channel();
        *self.session() = Some(Session {
            question,
            answer: sender,
        });
        let choice = self
            .open_dialog(owner_label, question.has_subtitled)
            .map(|()| wait_for_answer(&receiver, abandon));
        self.end_session();
        choice
    }

    pub fn bring_to_front(&self) {
        if let Some(window) = self.controls.app.get_webview_window(EXPORT_CHOICE_LABEL) {
            let _ = window.set_focus();
        }
    }

    fn end_session(&self) {
        self.session().take();
        if let Some(window) = self.controls.app.get_webview_window(EXPORT_CHOICE_LABEL) {
            let _ = window.destroy();
        }
    }

    fn open_dialog(&self, owner_label: &str, has_subtitled: bool) -> Result<(), String> {
        let owner = self
            .controls
            .app
            .get_webview_window(owner_label)
            .ok_or("fenêtre de fin absente")?;
        let monitor = owner
            .current_monitor()
            .ok()
            .flatten()
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour le choix du profil")?;
        let spec = WindowSpec {
            label: Cow::Borrowed(EXPORT_CHOICE_LABEL),
            width: WIDTH,
            height: if has_subtitled {
                HEIGHT_WITH_SOURCE
            } else {
                HEIGHT
            },
            anchor: Anchor::Center,
            is_interactive: true,
        };
        let window = self
            .controls
            .open_owned_hidden(&spec, &monitor, Some(&owner))?;
        // Fermée par un autre moyen (Alt + F4) : vaut « Annuler », jamais une attente sans fin.
        let this = self.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                this.answer(None);
            }
        });
        self.controls
            .show_when_ready(&window, EXPORT_CHOICE_LABEL)?;
        window
            .set_focus()
            .map_err(|error| format!("focus du choix du profil : {error}"))
    }

    /// Transmet la réponse à celui qui attend ; sans fenêtre ouverte, elle est ignorée.
    fn answer(&self, choice: Option<ExportChoice>) {
        if let Some(session) = self.session().as_ref() {
            let _ = session.answer.send(choice);
        }
    }

    /// La réponse de la page : contrôlée, refusée si un mot n'est pas dans la liste.
    fn receive(&self, request: Option<ChoiceRequest>) -> Result<(), String> {
        let Some(request) = request else {
            self.answer(None);
            return Ok(());
        };
        let has_subtitled = self
            .session()
            .as_ref()
            .is_some_and(|session| session.question.has_subtitled);
        let choice = ExportChoice::parse(&request.profile, &request.source, has_subtitled)
            .ok_or(CHOICE_REFUSED)?;
        self.answer(Some(choice));
        Ok(())
    }
}

/// Attend la réponse, en relisant le drapeau d'abandon ; sans réponse possible, rien n'est exporté.
fn wait_for_answer(
    receiver: &Receiver<Option<ExportChoice>>,
    abandon: &AtomicBool,
) -> Option<ExportChoice> {
    while !abandon.load(Ordering::Relaxed) {
        match receiver.recv_timeout(POLL) {
            Ok(choice) => return choice,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    None
}

/// Les profils à afficher ; `None` sans choix en cours, ou pour toute autre fenêtre.
#[tauri::command]
pub fn export_choice_state(
    window: tauri::Window,
    choices: State<'_, ExportChoiceWindow>,
) -> Option<ChoiceState> {
    if window.label() != EXPORT_CHOICE_LABEL {
        return None;
    }
    choices
        .session()
        .as_ref()
        .map(|session| session.question.state())
}

/// « Exporter » (un choix) ou « Annuler » (`None`, ou Échap).
#[tauri::command]
pub fn answer_export_choice(
    window: tauri::Window,
    choice: Option<ChoiceRequest>,
    choices: State<'_, ExportChoiceWindow>,
) -> Result<(), String> {
    if window.label() != EXPORT_CHOICE_LABEL {
        return Err(CHOICE_REFUSED.into());
    }
    choices.receive(choice)
}
