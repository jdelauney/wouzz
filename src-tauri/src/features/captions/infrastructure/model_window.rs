// La fenêtre « caption-model » : à la première coche de « Sous-titres », elle annonce le téléchargement
// du modèle et sa taille, attend « Télécharger », montre l'avancement, puis dit pourquoi un
// téléchargement a échoué. Son contenu est en React (`src/app/caption-model/`) ; ce fichier la crée, la
// protège de la capture, pilote le téléchargement et rend au menu un oui (modèle prêt) ou un non.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; si elle ne peut l'être, elle ne s'ouvre pas, et rien n'est téléchargé.
// Rien ne part sur le réseau avant le clic « Télécharger ».

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use serde::Serialize;
use tauri::{Emitter, Manager, State, WindowEvent};

use super::model_download::{DownloadError, ModelDownloader};
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::system_context;

pub const CAPTION_MODEL_LABEL: &str = "caption-model";
/// Événement envoyé à la fenêtre à chaque changement d'état (`DialogState`).
const EVENT_STATE: &str = "caption-model-state";

// Une boîte de dialogue : le texte le plus long, la barre d'avancement et les boutons y tiennent.
const CAPTION_MODEL_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(CAPTION_MODEL_LABEL),
    width: 460.0,
    height: 340.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Où en est la fenêtre : elle annonce, elle télécharge, ou elle dit pourquoi ça a raté.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ask,
    Downloading(u8),
    Failed(DownloadError),
}

/// L'état tel que la page le reçoit : une liste fermée de mots, jamais un message brut.
#[derive(Clone, Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DialogState {
    phase: &'static str,
    percent: u8,
    problem: Option<&'static str>,
    size_megabytes: u64,
}

impl Phase {
    fn state(self, size_megabytes: u64) -> DialogState {
        let (phase, percent, problem) = match self {
            Self::Ask => ("ask", 0, None),
            Self::Downloading(percent) => ("downloading", percent, None),
            Self::Failed(error) => ("failed", 0, Some(error.code())),
        };
        DialogState {
            phase,
            percent,
            problem,
            size_megabytes,
        }
    }
}

/// Une fenêtre ouverte : son état, de quoi arrêter le téléchargement, et où envoyer la réponse.
struct Session {
    phase: Phase,
    cancel: Arc<AtomicBool>,
    answer: Option<Sender<bool>>,
}

/// Adaptateur Tauri de l'accord du créateur. Une copie est gérée par Tauri : les commandes de la
/// fenêtre y trouvent la session en cours.
#[derive(Clone)]
pub struct CaptionModelWindow {
    controls: ControlWindows,
    downloader: Arc<ModelDownloader>,
    session: Arc<Mutex<Option<Session>>>,
}

impl CaptionModelWindow {
    pub fn new(controls: ControlWindows, downloader: Arc<ModelDownloader>) -> Self {
        Self {
            controls,
            downloader,
            session: Arc::new(Mutex::new(None)),
        }
    }

    /// Le modèle est-il déjà sur le PC ? (Alors la case se coche sans fenêtre.)
    pub fn is_model_present(&self) -> bool {
        self.downloader.is_present()
    }

    fn session(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ouvre la fenêtre et attend le résultat : `true` si le modèle est maintenant sur le PC.
    /// Bloque jusqu'à la réponse du créateur : à appeler hors du fil principal.
    pub fn ask(&self) -> bool {
        if self.is_model_present() {
            return true;
        }
        let (sender, receiver) = mpsc::channel();
        if !self.begin_session(sender) {
            self.bring_to_front();
            return false;
        }
        let granted = match self.open_dialog() {
            Ok(()) => receiver.recv().unwrap_or(false),
            Err(reason) => {
                log_failure(&reason);
                false
            }
        };
        self.end_session();
        granted
    }

    /// Une seule fenêtre à la fois : `false` si une est déjà ouverte.
    fn begin_session(&self, answer: Sender<bool>) -> bool {
        let mut session = self.session();
        if session.is_some() {
            return false;
        }
        *session = Some(Session {
            phase: Phase::Ask,
            cancel: Arc::new(AtomicBool::new(false)),
            answer: Some(answer),
        });
        true
    }

    /// Ferme la fenêtre ; un téléchargement encore en cours s'arrête et efface son fichier temporaire.
    fn end_session(&self) {
        if let Some(session) = self.session().take() {
            session.cancel.store(true, Ordering::Relaxed);
        }
        if let Some(window) = self.controls.app.get_webview_window(CAPTION_MODEL_LABEL) {
            let _ = window.destroy();
        }
    }

    fn open_dialog(&self) -> Result<(), String> {
        let monitor = system_context::screen_under_cursor()
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour la fenêtre du modèle")?;
        let window = self.controls.open_hidden(&CAPTION_MODEL_WINDOW, &monitor)?;
        // Fermée par un autre moyen (Alt + F4) : vaut « Annuler », jamais une attente sans fin.
        let this = self.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                this.answer(false);
            }
        });
        self.controls
            .show_when_ready(&window, CAPTION_MODEL_LABEL)?;
        window
            .set_focus()
            .map_err(|error| format!("focus de la fenêtre du modèle : {error}"))
    }

    fn bring_to_front(&self) {
        if let Some(window) = self.controls.app.get_webview_window(CAPTION_MODEL_LABEL) {
            let _ = window.set_focus();
        }
    }

    /// Transmet le résultat à celui qui attend ; sans fenêtre ouverte, il est ignoré.
    fn answer(&self, granted: bool) {
        if let Some(answer) = self.session().as_mut().and_then(|s| s.answer.take()) {
            let _ = answer.send(granted);
        }
    }

    fn state(&self) -> Option<DialogState> {
        let size = self.downloader.size_megabytes();
        self.session().as_ref().map(|s| s.phase.state(size))
    }

    /// Change la phase de la session identifiée par `cancel`, et prévient la fenêtre. Une session
    /// fermée entre-temps (ou remplacée par une autre) n'est pas touchée.
    fn set_phase(&self, cancel: &Arc<AtomicBool>, phase: Phase) {
        let size = self.downloader.size_megabytes();
        let state = {
            let mut guard = self.session();
            match guard.as_mut() {
                Some(session) if Arc::ptr_eq(&session.cancel, cancel) => {
                    session.phase = phase;
                    phase.state(size)
                }
                _ => return,
            }
        };
        let _ = self
            .controls
            .app
            .emit_to(CAPTION_MODEL_LABEL, EVENT_STATE, state);
    }

    /// « Télécharger » : lance la lecture du modèle sur un fil à part. Sans annonce en attente
    /// (déjà lancé, déjà raté), rien ne se passe : le réseau ne s'ouvre qu'une fois, sur ce clic.
    fn start_download(&self) {
        let cancel = {
            let mut guard = self.session();
            match guard.as_mut() {
                Some(session) if session.phase == Phase::Ask => {
                    session.phase = Phase::Downloading(0);
                    Arc::clone(&session.cancel)
                }
                _ => return,
            }
        };
        self.set_phase(&cancel, Phase::Downloading(0));
        let this = self.clone();
        thread::spawn(move || this.run_download(&cancel));
    }

    fn run_download(&self, cancel: &Arc<AtomicBool>) {
        let mut on_progress = |percent| self.set_phase(cancel, Phase::Downloading(percent));
        match self.downloader.ensure(cancel, &mut on_progress) {
            Ok(_) => self.answer_if_current(cancel),
            Err(error) => self.set_phase(cancel, Phase::Failed(error)),
        }
    }

    /// Le modèle est posé : la fenêtre se ferme et le menu coche la case.
    fn answer_if_current(&self, cancel: &Arc<AtomicBool>) {
        let is_current = self
            .session()
            .as_ref()
            .is_some_and(|session| Arc::ptr_eq(&session.cancel, cancel));
        if is_current {
            self.answer(true);
        }
    }

    /// « Annuler », « Fermer » ou Échap, selon la phase : annonce et message se ferment ;
    /// un téléchargement en cours s'arrête (la fenêtre dit alors « annulé »).
    fn cancel(&self) {
        let downloading_cancel = {
            let guard = self.session();
            match guard.as_ref() {
                Some(session) if matches!(session.phase, Phase::Downloading(_)) => {
                    Some(Arc::clone(&session.cancel))
                }
                _ => None,
            }
        };
        match downloading_cancel {
            Some(cancel) => cancel.store(true, Ordering::Relaxed),
            None => self.answer(false),
        }
    }
}

/// Seule la fenêtre du modèle peut appeler ces commandes ; son nom vient de Tauri, jamais de la page.
fn is_caption_model(window: &tauri::Window) -> bool {
    window.label() == CAPTION_MODEL_LABEL
}

/// L'état à afficher ; `None` sans fenêtre en cours (ou appel d'une autre fenêtre).
#[tauri::command]
pub fn caption_model_state(
    window: tauri::Window,
    model: State<'_, CaptionModelWindow>,
) -> Option<DialogState> {
    if !is_caption_model(&window) {
        return None;
    }
    model.state()
}

/// « Télécharger » : lance le téléchargement annoncé.
#[tauri::command]
pub fn start_caption_model_download(window: tauri::Window, model: State<'_, CaptionModelWindow>) {
    if is_caption_model(&window) {
        model.start_download();
    }
}

/// « Annuler » (annonce ou téléchargement), « Fermer » (message) ou Échap.
#[tauri::command]
pub fn cancel_caption_model(window: tauri::Window, model: State<'_, CaptionModelWindow>) {
    if is_caption_model(&window) {
        model.cancel();
    }
}

/// Seule la raison technique va au journal ; le créateur n'en voit que le message de la fenêtre.
fn log_failure(reason: &str) {
    eprintln!("fenêtre du modèle de sous-titres : {reason}");
}
