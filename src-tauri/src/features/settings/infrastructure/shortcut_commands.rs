// Les commandes de la rubrique « Raccourcis » des Réglages : lire la liste, suspendre les raccourcis le temps
// d'une capture, attribuer le raccourci pressé. La page n'envoie que des modificateurs et un code de touche ;
// le cœur est la seule source : il contrôle la combinaison (liste blanche), un seul raccourci par action,
// puis demande à Windows de le poser. Au moindre refus, l'ancien raccourci est gardé et la page reçoit
// un message en clair, sans détail technique. Comme les autres commandes des Réglages, elles n'obéissent
// qu'à la fenêtre `settings` et sont refusées pendant un enregistrement. Commandes asynchrones : jamais
// sur le fil principal ; l'attente du fil des raccourcis se fait sur un fil à part.
//
// Une capture jamais close ne doit pas laisser Wouzz sans raccourci : la fenêtre qui perd le focus ou se
// ferme les repose (`on_window_event`), et le fil des raccourcis les repose d'office au bout d'un délai.

use serde::Serialize;
use tauri::{AppHandle, Manager, State, WindowEvent};

use super::appearance_commands::ensure_allowed;
use super::settings_window::SETTINGS_LABEL;
use crate::features::input::domain::shortcut::{Shortcut, ShortcutAction, ShortcutMap};
use crate::features::input::infrastructure::hotkey::{ApplyError, GlobalHotkeys};
use crate::features::overlay::AnnotationsState;
use crate::features::recording::RecordingService;
use crate::features::settings::SettingsService;
use crate::features::tray::refresh_base_tooltip;

const NOT_ALLOWED: &str = "Réglage refusé.";
const UNAVAILABLE: &str = "Les raccourcis ne sont pas disponibles pour le moment. Relancez Wouzz.";
const NOT_SET: &str = "Wouzz n'a pas pu poser ce raccourci. L'ancien est gardé.";
const SAVE_FAILED: &str = "Wouzz n'a pas pu garder ce raccourci. L'ancien est gardé.";

/// Une ligne de la liste : l'action, son nom, son raccourci en vigueur écrit en clair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutRow {
    pub action: ShortcutAction,
    pub title: &'static str,
    pub label: String,
    /// Le raccourci d'origine est en vigueur : « Rétablir » n'a rien à faire.
    pub is_default: bool,
}

fn rows_of(table: &ShortcutMap) -> Vec<ShortcutRow> {
    ShortcutAction::ALL
        .into_iter()
        .map(|action| ShortcutRow {
            action,
            title: action.title(),
            label: table.get(action).label(),
            is_default: table.get(action) == action.origin(),
        })
        .collect()
}

fn is_settings(window: &tauri::Window) -> Result<(), String> {
    if window.label() == SETTINGS_LABEL {
        Ok(())
    } else {
        Err(NOT_ALLOWED.to_string())
    }
}

/// La liste des actions et leur raccourci, à l'ouverture de la rubrique.
#[tauri::command]
pub async fn shortcuts_view(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
) -> Result<Vec<ShortcutRow>, String> {
    is_settings(&window)?;
    Ok(rows_of(&settings.shortcuts()))
}

/// Le raccourci en vigueur d'une action, écrit en clair (« Ctrl + Maj + R ») : la barre d'enregistrement
/// et l'accueil le montrent. Lecture seule, ouverte à toute fenêtre de Wouzz : rien de personnel.
#[tauri::command]
pub async fn shortcut_label(
    action: ShortcutAction,
    settings: State<'_, SettingsService>,
) -> Result<String, String> {
    Ok(settings.shortcuts().get(action).label())
}

/// Début d'une capture : tous les raccourcis de Wouzz sont retirés, pour que presser Ctrl + Maj + R ne
/// lance pas un enregistrement. Ils reviennent à la fin de la capture, à la perte du focus, à la fermeture.
#[tauri::command]
pub async fn begin_shortcut_capture(
    window: tauri::Window,
    app: AppHandle,
    recording: State<'_, RecordingService>,
) -> Result<(), String> {
    ensure_allowed(&window, &recording)?;
    let hotkeys = app.try_state::<GlobalHotkeys>();
    hotkeys.ok_or(UNAVAILABLE.to_string())?.suspend();
    Ok(())
}

/// Fin d'une capture sans attribution (Échap, perte du focus) : les raccourcis sont reposés.
#[tauri::command]
pub async fn end_shortcut_capture(window: tauri::Window, app: AppHandle) -> Result<(), String> {
    is_settings(&window)?;
    resume_shortcuts(&app);
    Ok(())
}

/// Attribue le raccourci pressé à l'action. Rend la liste à jour, ou le message du refus : l'ancien raccourci
/// est alors gardé et les raccourcis sont reposés.
#[tauri::command]
pub async fn assign_shortcut(
    window: tauri::Window,
    app: AppHandle,
    action: ShortcutAction,
    shortcut: Shortcut,
    recording: State<'_, RecordingService>,
) -> Result<Vec<ShortcutRow>, String> {
    ensure_allowed(&window, &recording)?;
    // La pose attend le fil des raccourcis et l'écriture du fichier : hors du fil des commandes.
    tauri::async_runtime::spawn_blocking(move || assign(&app, action, shortcut))
        .await
        .map_err(|_| NOT_SET.to_string())?
}

/// « Rétablir » : ramène le raccourci d'origine de l'action. Même chemin que l'attribution : si l'origine est
/// prise par une autre action de Wouzz (nommée) ou par une autre application, le message le dit et le
/// raccourci actuel reste en vigueur.
#[tauri::command]
pub async fn restore_shortcut(
    window: tauri::Window,
    app: AppHandle,
    action: ShortcutAction,
    recording: State<'_, RecordingService>,
) -> Result<Vec<ShortcutRow>, String> {
    ensure_allowed(&window, &recording)?;
    tauri::async_runtime::spawn_blocking(move || assign(&app, action, action.origin()))
        .await
        .map_err(|_| NOT_SET.to_string())?
}

fn assign(
    app: &AppHandle,
    action: ShortcutAction,
    shortcut: Shortcut,
) -> Result<Vec<ShortcutRow>, String> {
    let settings = app.state::<SettingsService>();
    let hotkeys = app.try_state::<GlobalHotkeys>().ok_or(UNAVAILABLE)?;
    let current = settings.shortcuts();
    let next = current.with(action, shortcut).map_err(|error| {
        hotkeys.resume();
        error.message()
    })?;
    let posed = hotkeys.apply(next.clone()).map_err(|error| match error {
        ApplyError::Refused(refused) => taken_elsewhere(refused, &next),
        ApplyError::Unreachable => NOT_SET.to_string(),
    })?;
    if let Err(error) = settings.save_shortcuts(next.clone()) {
        eprintln!("réglages : raccourci non écrit : {error}");
        // Écrit d'abord, retenu ensuite : le fichier n'a pas pu l'être, l'ancien raccourci revient.
        let _ = hotkeys.apply(current);
        return Err(SAVE_FAILED.to_string());
    }
    // L'infobulle de l'icône suit le raccourci de l'enregistrement, posé ou non maintenant.
    refresh_base_tooltip(app, &next, &posed);
    if let Some(annotations) = app.try_state::<AnnotationsState>() {
        annotations.set_hold_shortcut(next.get(ShortcutAction::Annotate));
    }
    Ok(rows_of(&next))
}

/// Le refus de Windows nomme l'action refusée et le raccourci qu'elle devait avoir, en clair.
fn taken_elsewhere(action: ShortcutAction, next: &ShortcutMap) -> String {
    format!(
        "Le raccourci de « {} » ({}) est déjà pris par une autre application. L'ancien est gardé.",
        action.title(),
        next.get(action).label()
    )
}

/// Repose les raccourcis retirés par une capture ; sans effet s'ils sont en place.
fn resume_shortcuts(app: &AppHandle) {
    if let Some(hotkeys) = app.try_state::<GlobalHotkeys>() {
        hotkeys.resume();
    }
}

/// La fenêtre des Réglages perd le focus ou se ferme : une capture en cours est finie, les raccourcis reviennent.
pub fn on_window_event(app: &AppHandle, label: &str, event: &WindowEvent) {
    let is_end = matches!(event, WindowEvent::Destroyed | WindowEvent::Focused(false));
    if label == SETTINGS_LABEL && is_end {
        resume_shortcuts(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_follow_the_table_and_use_camel_case() {
        let zoom = Shortcut {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: 0x5A,
        };
        let table = ShortcutMap::default()
            .with(ShortcutAction::Zoom, zoom)
            .unwrap();
        let rows = rows_of(&table);
        assert_eq!(rows.len(), ShortcutAction::ALL.len());
        let zoom_row = serde_json::to_string(&rows[2]).unwrap();
        assert_eq!(
            zoom_row,
            r#"{"action":"zoom","title":"Zoom en direct","label":"Ctrl + Alt + Z","isDefault":false}"#
        );
        assert!(rows[0].is_default);
    }
}
