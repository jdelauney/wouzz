// La fenêtre « mic-warning » : l'avertissement « aucun micro » ou l'explication « accès refusé »,
// montrés AVANT le compte à rebours. Son contenu est en React (`src/app/mic-warning/`) ; ce fichier
// la crée, la protège de la capture, attend la réponse du créateur et l'ouvre vers les paramètres
// du micro de Windows.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; si elle ne peut l'être, elle ne s'ouvre pas et rien ne démarre.

use std::borrow::Cow;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Deserialize;
use tauri::{Manager, State, WebviewWindow, WindowEvent};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

use super::control_windows::{Anchor, ControlWindows, WindowSpec};
use super::system_context;
use crate::features::recording::{MicChoice, MicStatus, MicrophonePrompt};

pub const MIC_WARNING_LABEL: &str = "mic-warning";

// Une boîte de dialogue : le texte le plus long (accès refusé) tient dans cette hauteur.
const MIC_WARNING_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(MIC_WARNING_LABEL),
    width: 460.0,
    height: 320.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Une valeur de `ShellExecuteW` au-dessus de 32 veut dire « lancé » (le reste sont des erreurs).
const SHELL_EXECUTE_MIN_SUCCESS: isize = 32;

/// L'état d'un avertissement ouvert : de quoi il parle, et où envoyer la réponse.
#[derive(Default)]
struct Pending {
    status: Option<MicStatus>,
    answer: Option<Sender<MicChoice>>,
}

/// Adaptateur Tauri de `MicrophonePrompt`. Une copie est gérée par Tauri : les commandes de la
/// fenêtre y trouvent l'avertissement en cours.
#[derive(Clone)]
pub struct MicWarningWindow {
    controls: ControlWindows,
    pending: Arc<Mutex<Pending>>,
}

impl MicWarningWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            pending: Arc::new(Mutex::new(Pending::default())),
        }
    }

    fn pending(&self) -> MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Transmet la réponse à celui qui attend ; sans avertissement en cours, elle est ignorée.
    fn answer(&self, choice: MicChoice) {
        if let Some(answer) = self.pending().answer.take() {
            let _ = answer.send(choice);
        }
    }

    fn open_dialog(&self) -> Result<WebviewWindow, String> {
        let screen = system_context::screen_under_cursor();
        let monitor = screen
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour l'avertissement du micro")?;
        let window = self.controls.open_hidden(&MIC_WARNING_WINDOW, &monitor)?;
        // Fermée par un autre moyen (Alt + F4) : l'avertissement vaut « Annuler », jamais une attente sans fin.
        let this = self.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                this.answer(MicChoice::Cancel);
            }
        });
        self.controls.show_when_ready(&window, MIC_WARNING_LABEL)?;
        // Le focus sur la fenêtre : Entrée valide le bouton principal, Échap annule.
        window
            .set_focus()
            .map_err(|error| format!("focus de l'avertissement du micro : {error}"))?;
        Ok(window)
    }

    fn close_dialog(&self) {
        if let Some(window) = self.controls.app.get_webview_window(MIC_WARNING_LABEL) {
            let _ = window.destroy();
        }
    }
}

impl MicrophonePrompt for MicWarningWindow {
    fn ask(&self, status: MicStatus) -> MicChoice {
        let (sender, receiver) = mpsc::channel();
        {
            let mut pending = self.pending();
            pending.status = Some(status);
            pending.answer = Some(sender);
        }
        let choice = match self.open_dialog() {
            Ok(_) => receiver.recv().unwrap_or(MicChoice::Cancel),
            Err(reason) => {
                // Sans fenêtre protégée, rien ne démarre : mieux vaut ne rien enregistrer qu'une
                // vidéo muette que personne n'a choisie.
                log_failure(&reason);
                MicChoice::Cancel
            }
        };
        *self.pending() = Pending::default();
        self.close_dialog();
        choice
    }

    fn bring_to_front(&self) {
        if let Some(window) = self.controls.app.get_webview_window(MIC_WARNING_LABEL) {
            let _ = window.set_focus();
        }
    }
}

/// Ce que la fenêtre doit dire : le texte de l'avertissement ou celui de l'explication.
fn warning_kind(status: MicStatus) -> Option<&'static str> {
    match status {
        MicStatus::NoMicrophone => Some("no-microphone"),
        MicStatus::AccessDenied => Some("access-denied"),
        MicStatus::Available => None,
    }
}

/// Les réponses que la fenêtre peut envoyer (validées à l'entrée de la commande).
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MicWarningAnswer {
    RecordWithoutVoice,
    Cancel,
}

/// Seule la fenêtre d'avertissement peut répondre ; son nom vient de Tauri, jamais de la page.
fn is_mic_warning(window: &tauri::Window) -> bool {
    window.label() == MIC_WARNING_LABEL
}

/// Quel avertissement afficher : `no-microphone` ou `access-denied` ; `None` sans avertissement en cours.
#[tauri::command]
pub fn mic_warning_kind(
    window: tauri::Window,
    warning: State<'_, MicWarningWindow>,
) -> Option<&'static str> {
    if !is_mic_warning(&window) {
        return None;
    }
    warning.pending().status.and_then(warning_kind)
}

/// La réponse du créateur : « Enregistrer sans voix » ou « Annuler » (ou Échap).
#[tauri::command]
pub fn answer_mic_warning(
    window: tauri::Window,
    answer: MicWarningAnswer,
    warning: State<'_, MicWarningWindow>,
) {
    if !is_mic_warning(&window) {
        return;
    }
    warning.answer(match answer {
        MicWarningAnswer::RecordWithoutVoice => MicChoice::RecordWithoutVoice,
        MicWarningAnswer::Cancel => MicChoice::Cancel,
    });
}

/// « Ouvrir les paramètres du micro » : ouvre la page de confidentialité du micro de Windows, puis
/// ferme l'explication sans rien démarrer (le créateur relance « Démarrer » une fois l'accès donné).
#[tauri::command]
pub fn open_microphone_settings(window: tauri::Window, warning: State<'_, MicWarningWindow>) {
    if !is_mic_warning(&window) {
        return;
    }
    if let Err(reason) = open_privacy_settings() {
        log_failure(&reason);
    }
    warning.answer(MicChoice::Cancel);
}

/// Ouvre `ms-settings:privacy-microphone` par le shell de Windows : adresse fixe, rien ne vient de la page.
pub fn open_privacy_settings() -> Result<(), String> {
    open_settings_page(w!("ms-settings:privacy-microphone"))
}

/// Ouvre une page des paramètres de Windows (`ms-settings:…`) par le shell. L'adresse est un
/// littéral du code (`w!`), jamais une valeur venue d'une page. Sert aussi à la caméra.
pub fn open_settings_page(address: PCWSTR) -> Result<(), String> {
    // SAFETY : `address` est un littéral UTF-16 terminé par zéro, valide pendant l'appel ;
    // aucune fenêtre parente ni paramètre, le shell lance seul la page des paramètres.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            address,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize > SHELL_EXECUTE_MIN_SUCCESS {
        Ok(())
    } else {
        Err("ouverture des paramètres de Windows refusée par le shell".to_string())
    }
}

/// Seule la raison technique va au journal ; le créateur peut toujours répondre ou annuler.
fn log_failure(reason: &str) {
    eprintln!("avertissement du micro : {reason}");
}
