// Les commandes du prompteur, appelées par ses pages : le texte et la position (fenêtre « prompter »),
// les préférences (fenêtres « prompter » et « settings »), le plein écran, la fermeture, et l'ouverture
// depuis le panneau. Chaque commande reconnaît la fenêtre à son nom (donné par Tauri, jamais par la
// page) et revérifie ce qu'elle reçoit. Asynchrones : une commande synchrone tourne sur le fil principal.

use tauri::{AppHandle, Emitter, State};

use super::prompter_preferences_store::FilePrompterPreferencesStore;
use super::prompter_store::FilePrompterStore;
use super::prompter_window::{PROMPTER_LABEL, PrompterWindow, log_failure};
use crate::features::prompter::domain::prompter_document::PrompterDocument;
use crate::features::prompter::domain::prompter_preferences::PrompterPreferences;
use crate::features::settings::infrastructure::settings_window::SETTINGS_LABEL;
use crate::features::tray::PANEL_LABEL;

/// Événement envoyé aux deux fenêtres après chaque enregistrement accepté des préférences.
const EVENT_PREFERENCES_CHANGED: &str = "prompter-preferences-changed";

const NOT_THE_PROMPTER: &str = "Cette fenêtre n'est pas le prompteur. Fermez cette fenêtre.";
const NOT_ALLOWED: &str = "Cette fenêtre ne règle pas le prompteur. Fermez cette fenêtre.";
const NOT_THE_PANEL: &str = "action refusée";

fn is_prompter(window: &tauri::Window) -> bool {
    window.label() == PROMPTER_LABEL
}

/// Les préférences se lisent et s'écrivent depuis le prompteur et depuis les Réglages, pas d'ailleurs.
fn may_use_preferences(window: &tauri::Window) -> bool {
    is_prompter(window) || window.label() == SETTINGS_LABEL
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

/// Le texte et la position de lecture gardés (ceux d'origine si le fichier manque ou est abîmé).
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

/// Garde le document. Un texte trop long est refusé (l'ancien est gardé, jamais tronqué en silence) ; une
/// position de lecture invalide repart de zéro.
#[tauri::command]
pub async fn save_prompter_document(
    window: tauri::Window,
    document: serde_json::Value,
    store: State<'_, FilePrompterStore>,
) -> Result<(), String> {
    if !is_prompter(&window) {
        return Err(NOT_THE_PROMPTER.to_string());
    }
    // Lu ici et non par Tauri : une position mal formée ne doit pas faire échouer l'envoi du texte.
    let document = PrompterDocument::from_page(document).map_err(|error| error.to_string())?;
    store.save(&document).map_err(|error| {
        log_failure("enregistrement du document refusé ou impossible");
        error.to_string()
    })
}

/// Les préférences gardées (celles d'origine si le fichier manque ou est abîmé).
#[tauri::command]
pub async fn prompter_preferences(
    window: tauri::Window,
    store: State<'_, FilePrompterPreferencesStore>,
) -> Result<PrompterPreferences, String> {
    if !may_use_preferences(&window) {
        return Err(NOT_ALLOWED.to_string());
    }
    Ok(store.load())
}

/// Garde les préférences, puis prévient le prompteur et les Réglages. La page envoie un JSON libre : le
/// cœur le lit lui-même pour refuser, avec un message clair, une valeur hors bornes ou d'un mauvais type
/// (les anciennes préférences restent).
#[tauri::command]
pub async fn save_prompter_preferences(
    window: tauri::Window,
    app: AppHandle,
    preferences: serde_json::Value,
    store: State<'_, FilePrompterPreferencesStore>,
) -> Result<(), String> {
    if !may_use_preferences(&window) {
        return Err(NOT_ALLOWED.to_string());
    }
    let preferences =
        PrompterPreferences::from_untrusted(preferences).map_err(|error| error.to_string())?;
    store.save(&preferences).map_err(|error| {
        log_failure("enregistrement des préférences refusé ou impossible");
        error.to_string()
    })?;
    for label in [PROMPTER_LABEL, SETTINGS_LABEL] {
        if let Err(error) = app.emit_to(label, EVENT_PREFERENCES_CHANGED, &preferences) {
            log_failure(&format!("préférences non envoyées à « {label} » : {error}"));
        }
    }
    Ok(())
}

/// Plein écran du prompteur, ou retour à sa taille. Réservé à la fenêtre `prompter`.
#[tauri::command]
pub async fn toggle_prompter_fullscreen(
    window: tauri::WebviewWindow,
    prompter: State<'_, PrompterWindow>,
) -> Result<bool, String> {
    if window.label() != PROMPTER_LABEL {
        return Err(NOT_THE_PROMPTER.to_string());
    }
    prompter.toggle_fullscreen(&window).map_err(|reason| {
        log_failure(&reason);
        "Le plein écran n'a pas pu être changé. Réessayez.".to_string()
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
