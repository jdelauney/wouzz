// La fenêtre « prompter » (US-036) : le créateur y écrit son texte, puis le lit pendant qu'il défile.
// Son contenu est en React (`src/features/prompter/`) ; ce fichier la crée, la protège de la capture,
// la montre quand son contenu est prêt, et porte ses commandes (lire, enregistrer, fermer, ouvrir).
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`). Si la protection échoue, elle ne s'ouvre pas et le créateur en est
// prévenu par une notification neutre (la cause exacte va au journal) : mieux vaut pas de prompteur qu'un prompteur dans la vidéo.
// Créer une WebView2 bloque le fil qui la crée : l'ouverture part toujours sur un fil à part.
// Le texte du créateur n'est jamais écrit dans un journal.

use std::borrow::Cow;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use tauri::{Emitter, LogicalSize, Manager, State, WebviewWindow, WindowEvent};

use crate::features::prompter::domain::prompter_document::PrompterDocument;
use crate::features::prompter::infrastructure::prompter_store::FilePrompterStore;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::system_context;
use crate::features::recording::{Notice, Notifier};
use crate::features::tray::PANEL_LABEL;

pub const PROMPTER_LABEL: &str = "prompter";
/// Événement envoyé à la page quand la fenêtre est fermée par un autre moyen que sa croix (Alt + F4) :
/// la page garde d'abord le texte, puis demande la fermeture.
const EVENT_CLOSE_REQUESTED: &str = "prompter-close-requested";
/// Événement envoyé à la page par le raccourci « lire ou mettre en pause » (la page ignore la vue « Écrire »).
const EVENT_TOGGLE: &str = "prompter-toggle";

const NOT_THE_PROMPTER: &str = "Cette fenêtre n'est pas le prompteur. Fermez cette fenêtre.";
const NOT_THE_PANEL: &str = "action refusée";
const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 240.0;

const PROMPTER_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(PROMPTER_LABEL),
    width: 520.0,
    height: 360.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Adaptateur Tauri du prompteur. Une copie est gérée par Tauri : le panneau l'ouvre.
#[derive(Clone)]
pub struct PrompterWindow {
    controls: ControlWindows,
    notifier: Arc<dyn Notifier>,
    /// Une seule création à la fois : deux clics rapides ne font pas deux fenêtres.
    creating: Arc<Mutex<()>>,
}

impl PrompterWindow {
    pub fn new(controls: ControlWindows, notifier: Arc<dyn Notifier>) -> Self {
        Self {
            controls,
            notifier,
            creating: Arc::new(Mutex::new(())),
        }
    }

    /// Ouvre le prompteur, ou ramène devant celui qui est déjà ouvert. Rend la main aussitôt.
    pub fn open(&self) {
        let this = self.clone();
        thread::spawn(move || this.open_now());
    }

    fn open_now(&self) {
        let _creation = self.creating.lock().unwrap_or_else(PoisonError::into_inner);
        let opened = match self.controls.app.get_webview_window(PROMPTER_LABEL) {
            Some(window) => bring_to_front(&window),
            None => self.create_and_show(),
        };
        if let Err(reason) = opened {
            log_failure(&reason);
            self.notifier.notify(Notice::PrompterUnavailable);
        }
    }

    fn create_and_show(&self) -> Result<(), String> {
        let monitor = system_context::screen_under_cursor()
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour le prompteur")?;
        let window = self.controls.open_hidden(&PROMPTER_WINDOW, &monitor)?;
        if let Err(reason) = self.make_resizable(&window) {
            let _ = window.destroy();
            return Err(reason);
        }
        self.controls.show_when_ready(&window, PROMPTER_LABEL)?;
        // Le prompteur est déjà montré : un focus refusé ne justifie pas une alerte au créateur.
        let _ = window.set_focus();
        Ok(())
    }

    /// Les fenêtres de contrôle ont une taille fixe ; le prompteur, lui, se redimensionne. Alt + F4 ne
    /// le ferme pas : la page garde d'abord le texte.
    fn make_resizable(&self, window: &WebviewWindow) -> Result<(), String> {
        window
            .set_resizable(true)
            .map_err(|error| error.to_string())?;
        window
            .set_min_size(Some(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT)))
            .map_err(|error| error.to_string())?;
        let app = self.controls.app.clone();
        window.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = app.emit_to(PROMPTER_LABEL, EVENT_CLOSE_REQUESTED, ());
            }
        });
        Ok(())
    }
}

fn bring_to_front(window: &WebviewWindow) -> Result<(), String> {
    window.unminimize().map_err(|error| error.to_string())?;
    window.show().map_err(|error| error.to_string())?;
    // Déjà montré : un focus refusé ne justifie pas une alerte.
    let _ = window.set_focus();
    Ok(())
}

/// Raccourci global « lire ou mettre en pause » : prévient la page du prompteur, sans la montrer ni lui donner
/// le focus (le créateur lit pendant qu'il enregistre dans une autre application). Prompteur fermé : rien.
pub fn toggle_prompter_playback(app: &tauri::AppHandle) {
    if app.get_webview_window(PROMPTER_LABEL).is_some() {
        let _ = app.emit_to(PROMPTER_LABEL, EVENT_TOGGLE, ());
    }
}

/// Seul le prompteur peut utiliser ses commandes ; son nom vient de Tauri, jamais de la page.
fn is_prompter(window: &tauri::Window) -> bool {
    window.label() == PROMPTER_LABEL
}

/// Seule la raison technique va au journal ; le créateur reçoit une notification.
fn log_failure(reason: &str) {
    eprintln!("prompteur : {reason}");
}

/// « Prompteur » du panneau : ouvre la fenêtre sur un fil à part. Réservé à la fenêtre `panel`.
#[tauri::command]
pub fn open_prompter(
    window: tauri::Window,
    prompter: State<'_, PrompterWindow>,
) -> Result<(), String> {
    if window.label() != PANEL_LABEL {
        return Err(NOT_THE_PANEL.to_string());
    }
    prompter.open();
    Ok(())
}

/// Le texte, la vitesse et la taille gardés (ceux d'origine si le fichier manque ou est abîmé).
#[tauri::command]
pub async fn prompter_document(
    window: tauri::Window,
    store: State<'_, FilePrompterStore>,
) -> Result<PrompterDocument, String> {
    if !is_prompter(&window) {
        return Err(NOT_THE_PROMPTER.to_string());
    }
    Ok(store.load())
}

/// Garde le document. Hors bornes, il est refusé et l'ancien est gardé ; jamais tronqué en silence.
#[tauri::command]
pub async fn save_prompter_document(
    window: tauri::Window,
    document: PrompterDocument,
    store: State<'_, FilePrompterStore>,
) -> Result<(), String> {
    if !is_prompter(&window) {
        return Err(NOT_THE_PROMPTER.to_string());
    }
    store.save(&document).map_err(|error| {
        log_failure("enregistrement du document refusé ou impossible");
        error.to_string()
    })
}

/// La croix et Échap du prompteur (la page a déjà gardé le texte). Asynchrone : `destroy` ne s'attend
/// pas lui-même sur le fil principal.
#[tauri::command]
pub async fn close_prompter(window: tauri::Window) {
    if is_prompter(&window) {
        let _ = window.destroy();
    }
}
