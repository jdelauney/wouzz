// La fenêtre « export-choice » : ouverte par « Exporter… », elle propose les profils et, quand elle
// existe, la version sous-titrée ; sans outil d'export, elle reste ouverte pour le télécharger (voir
// `export_tool_window.rs`). Son contenu est en React (`src/app/export-choice/`) ; ce fichier la
// crée, la protège de la capture, la rattache à sa fenêtre de fin et rend le choix du créateur.
//
// Règle du projet : protégée AVANT d'être montrée (`ControlWindows::open_owned_hidden`) ; si elle ne
// peut l'être, elle ne s'ouvre pas et rien n'est exporté. La page n'envoie qu'un identifiant de profil,
// le mot qui désigne la vidéo et, s'ils sont ajustés, des réglages pris dans des listes fermées.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::{LogicalSize, Manager, State, WindowEvent};

use super::export_profile_commands::{ProfileView, profile_views};
use super::export_tool_window::ToolState;
use crate::features::export::domain::export_choice::{ChoiceRequest, ExportChoice};
use crate::features::export::domain::export_profile_book::{ExportProfileBook, ListedProfile};
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};

pub const EXPORT_CHOICE_LABEL: &str = "export-choice";
pub(super) const CHOICE_REFUSED: &str =
    "Ce choix n'est pas disponible. Fermez la fenêtre, puis réessayez.";
/// Pendant l'attente, le drapeau d'abandon (fenêtre de fin fermée) est relu à ce rythme.
const POLL: Duration = Duration::from_millis(200);
const WIDTH: f64 = 560.0;
// La fenêtre est fixe et transparente : sa hauteur contient la carte, avec ou sans le choix de la vidéo.
const HEIGHT: f64 = 800.0;
const HEIGHT_WITH_SOURCE: f64 = 860.0;
/// Gardé libre autour de la fenêtre sur un petit écran ; la carte défile alors à l'intérieur.
const SCREEN_MARGIN: f64 = 64.0;

/// Ce qu'on demande au créateur : les profils, celui présélectionné, et s'il a une version sous-titrée.
#[derive(Clone, Debug)]
pub struct ChoiceQuestion {
    pub book: ExportProfileBook,
    pub selected: String,
    pub has_subtitled: bool,
    /// La dernière limite de « Taille maximale », pour préremplir son champ.
    pub last_limit: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceState {
    profiles: Vec<ProfileView>,
    selected: String,
    has_subtitled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_limit: Option<u32>,
    /// L'étape de l'outil d'export, quand la fenêtre en est là.
    tool: Option<ToolState>,
}

impl ChoiceQuestion {
    fn state(&self) -> ChoiceState {
        ChoiceState {
            profiles: profile_views(&self.book),
            selected: self.selected.clone(),
            has_subtitled: self.has_subtitled,
            last_limit: self.last_limit,
            tool: None,
        }
    }
}

/// Ce que la page répond au fil qui attend.
pub(super) enum Reply {
    Chosen(ExportChoice),
    /// « Télécharger » l'outil d'export.
    Download,
    /// « Annuler », « Fermer », Échap ou fenêtre fermée.
    Abandoned,
}

/// Une fenêtre ouverte : sa question, son étape, et où envoyer la réponse.
pub(super) struct Session {
    question: ChoiceQuestion,
    /// `None` tant que la fenêtre propose les profils.
    pub(super) tool: Option<ToolState>,
    /// Le drapeau d'arrêt de l'export : « Annuler » après le choix ou pendant le téléchargement le lève.
    cancel: Arc<AtomicBool>,
    /// « Exporter » est parti : la recherche de l'outil a commencé.
    is_answered: bool,
    pub(super) reply: Sender<Reply>,
}

impl Session {
    /// Faux une fois « Exporter » parti, et pendant l'étape de l'outil.
    fn accepts_choice(&self) -> bool {
        !self.is_answered && self.tool.is_none()
    }

    /// La limite est refusée : un autre choix est attendu, et « Annuler » ne fait que refermer.
    fn reopen(&mut self) {
        self.is_answered = false;
        self.tool = None;
    }

    fn choose(&mut self, choice: ExportChoice) {
        self.is_answered = true;
        let _ = self.reply.send(Reply::Chosen(choice));
    }

    /// Le créateur renonce. Passé le choix, plus personne n'attend forcément de réponse (recherche ou
    /// téléchargement de l'outil) : le drapeau d'arrêt se lève aussi. Rend `true` dans ce cas.
    fn abandon(&self) -> bool {
        let is_under_way = self.is_answered || self.tool.is_some();
        if is_under_way {
            self.cancel.store(true, Ordering::Relaxed);
        }
        let _ = self.reply.send(Reply::Abandoned);
        is_under_way
    }
}

/// La fenêtre ouverte pour un export, vue du fil qui attend : elle se ferme quand il la lâche.
pub struct ChoiceDialog {
    pub(super) windows: ExportChoiceWindow,
    pub(super) cancel: Arc<AtomicBool>,
    replies: Receiver<Reply>,
}

impl ChoiceDialog {
    /// Le choix du créateur ; `None` s'il renonce.
    pub fn choice(&self) -> Option<ExportChoice> {
        match self.wait_reply() {
            Some(Reply::Chosen(choice)) => Some(choice),
            _ => None,
        }
    }

    /// Attend la page en relisant le drapeau d'arrêt (fenêtre de fin fermée).
    pub(super) fn wait_reply(&self) -> Option<Reply> {
        while !self.cancel.load(Ordering::Relaxed) {
            match self.replies.recv_timeout(POLL) {
                Ok(reply) => return Some(reply),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        None
    }
}

impl Drop for ChoiceDialog {
    fn drop(&mut self) {
        self.windows.end_session();
    }
}

/// Adaptateur Tauri du choix. Une copie est gérée par Tauri : les commandes de la fenêtre y trouvent la
/// session en cours. Une seule à la fois : la place de l'export est prise avant d'ouvrir.
#[derive(Clone)]
pub struct ExportChoiceWindow {
    pub(super) controls: ControlWindows,
    session: Arc<Mutex<Option<Session>>>,
}

impl ExportChoiceWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            session: Arc::new(Mutex::new(None)),
        }
    }

    pub(super) fn session(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ouvre la fenêtre rattachée à `owner_label` ; `Err` si elle n'a pas pu s'ouvrir. `cancel` est
    /// le drapeau d'arrêt de l'export. Bloque : hors du fil principal.
    pub fn open(
        &self,
        owner_label: &str,
        question: ChoiceQuestion,
        cancel: Arc<AtomicBool>,
    ) -> Result<ChoiceDialog, String> {
        let (sender, replies) = mpsc::channel();
        let has_subtitled = question.has_subtitled;
        *self.session() = Some(Session {
            question,
            tool: None,
            cancel: Arc::clone(&cancel),
            is_answered: false,
            reply: sender,
        });
        let dialog = ChoiceDialog {
            windows: self.clone(),
            cancel,
            replies,
        };
        // Un échec lâche `dialog`, qui referme la session.
        self.open_dialog(owner_label, has_subtitled)?;
        Ok(dialog)
    }

    /// Un profil de la liste proposée ; `None` sans fenêtre ou une fois « Exporter » parti.
    pub(super) fn offered_profile(&self, id: &str) -> Option<ListedProfile> {
        self.session()
            .as_ref()
            .filter(|session| session.accepts_choice())?
            .question
            .book
            .find(id)
    }

    /// La liste a changé : « Exporter » doit connaître le nouveau profil.
    pub(super) fn offer(&self, book: ExportProfileBook) {
        if let Some(session) = self.session().as_mut() {
            session.question.book = book;
        }
    }

    /// De retour aux profils : la fenêtre, resserrée autour de l'outil, reprend sa taille.
    pub(super) fn leave_tool(&self) {
        let has_subtitled = {
            let mut session = self.session();
            let Some(session) = session.as_mut() else {
                return;
            };
            if session.tool.take().is_none() {
                return;
            }
            session.question.has_subtitled
        };
        let Some(window) = self.controls.app.get_webview_window(EXPORT_CHOICE_LABEL) else {
            return;
        };
        if let Ok(Some(monitor)) = window.current_monitor() {
            let height = height_on(&monitor, has_subtitled);
            let _ = window.set_size(LogicalSize::new(WIDTH, height));
            let _ = window.center();
        }
    }

    pub(super) fn reopen(&self) {
        if let Some(session) = self.session().as_mut() {
            session.reopen();
        }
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
            height: height_on(&monitor, has_subtitled),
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
                this.abandon();
            }
        });
        self.controls
            .show_when_ready(&window, EXPORT_CHOICE_LABEL)?;
        window
            .set_focus()
            .map_err(|error| format!("focus du choix du profil : {error}"))
    }

    /// Sans session (fermeture par le cœur, à la fin du choix), rien n'est annulé. Rend `true` si
    /// l'export était déjà parti.
    fn abandon(&self) -> bool {
        self.session().as_ref().is_some_and(Session::abandon)
    }

    /// « Annuler » depuis la page : la fenêtre se ferme tout de suite si le fil de travail est occupé
    /// à chercher ou à télécharger l'outil.
    fn abandon_from_page(&self) {
        if self.abandon()
            && let Some(window) = self.controls.app.get_webview_window(EXPORT_CHOICE_LABEL)
        {
            let _ = window.destroy();
        }
    }

    /// La réponse de la page : contrôlée, refusée si un mot n'est pas dans la liste.
    fn receive(&self, request: Option<ChoiceRequest>) -> Result<(), String> {
        let Some(request) = request else {
            self.abandon_from_page();
            return Ok(());
        };
        let mut session = self.session();
        // Sans fenêtre, ou déjà répondue, un choix est ignoré.
        let Some(session) = session.as_mut().filter(|session| session.accepts_choice()) else {
            return Ok(());
        };
        let question = &session.question;
        let choice = ExportChoice::parse(&question.book, request, question.has_subtitled)
            .ok_or(CHOICE_REFUSED)?;
        session.choose(choice);
        Ok(())
    }
}

/// La hauteur voulue, ramenée à celle de l'écran.
fn height_on(monitor: &tauri::Monitor, has_subtitled: bool) -> f64 {
    let wanted = if has_subtitled {
        HEIGHT_WITH_SOURCE
    } else {
        HEIGHT
    };
    let screen = f64::from(monitor.work_area().size.height) / monitor.scale_factor();
    wanted.min(screen - SCREEN_MARGIN)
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
    choices.session().as_ref().map(|session| ChoiceState {
        tool: session.tool,
        ..session.question.state()
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> (Session, Receiver<Reply>, Arc<AtomicBool>) {
        let (reply, replies) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let session = Session {
            question: ChoiceQuestion {
                book: ExportProfileBook::default(),
                selected: "youtube".to_string(),
                has_subtitled: false,
                last_limit: None,
            },
            tool: None,
            cancel: Arc::clone(&cancel),
            is_answered: false,
            reply,
        };
        (session, replies, cancel)
    }

    #[test]
    fn giving_up_before_the_choice_cancels_nothing() {
        let (session, replies, cancel) = session();

        assert!(!session.abandon());

        assert!(!cancel.load(Ordering::Relaxed));
        assert!(matches!(replies.try_recv(), Ok(Reply::Abandoned)));
    }

    // Pendant la recherche de ffmpeg : personne ne lit la réponse, le drapeau doit arrêter l'export.
    #[test]
    fn giving_up_after_the_choice_stops_the_export() {
        let (mut session, _replies, cancel) = session();
        let request = ChoiceRequest {
            profile: "youtube".to_string(),
            source: "original".to_string(),
            settings: None,
        };
        let book = &session.question.book;
        session.choose(ExportChoice::parse(book, request, false).expect("choix"));
        assert!(!cancel.load(Ordering::Relaxed));

        assert!(session.abandon());

        assert!(cancel.load(Ordering::Relaxed));
    }

    #[test]
    fn a_refused_limit_accepts_another_choice_and_giving_up_then_cancels_nothing() {
        let (mut session, replies, cancel) = session();
        let choose = |session: &mut Session| {
            let request = ChoiceRequest {
                profile: "youtube".to_string(),
                source: "original".to_string(),
                settings: None,
            };
            let book = &session.question.book;
            let choice = ExportChoice::parse(book, request, false).expect("choix");
            session.choose(choice);
        };
        choose(&mut session);
        assert!(!session.accepts_choice(), "un seul envoi à la fois");

        session.reopen();
        assert!(session.accepts_choice());
        choose(&mut session);
        assert_eq!(
            replies
                .try_iter()
                .filter(|reply| matches!(reply, Reply::Chosen(_)))
                .count(),
            2
        );

        session.reopen();
        assert!(!session.abandon(), "rien n'est en cours");
        assert!(!cancel.load(Ordering::Relaxed));
    }
}
