// L'état que montre le panneau de l'icône, et ce que le panneau peut demander.
//
// Le cœur construit UN instantané (effets, enregistrement, pause, frappe, son du PC, sous-titres,
// bulle caméra) et l'envoie à la fenêtre
// `panel` à chaque changement, d'où qu'il vienne (raccourci, barre, menu, panneau) : le panneau
// n'a aucun état métier, il affiche ce reçu. Les actions de la page forment une liste fermée ;
// toute autre est refusée.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use super::MenuControls;
use super::panel_toggles::{
    toggle_camera_bubble, toggle_captions, toggle_effects, toggle_system_sound, toggle_typing,
};
use super::panel_window::{PANEL_LABEL, PanelWindow};
use super::recording_actions::run_recording_action;
use crate::features::recording::RecordingService;

/// Événement reçu par la fenêtre `panel` : la charge est un `PanelSnapshot`.
const EVENT_PANEL_STATE: &str = "panel-state";

/// Ce que le panneau affiche, en un seul objet (traduit en JSON pour la page).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSnapshot {
    pub effects_active: bool,
    pub is_recording: bool,
    pub is_paused: bool,
    pub typing_enabled: bool,
    pub system_sound_enabled: bool,
    pub captions_enabled: bool,
    pub camera_checked: bool,
}

/// Les seules actions que la page peut demander ; son nom vient de la page, donc inconnu par défaut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelAction {
    Effects,
    Recording,
    Pause,
    Typing,
    SystemSound,
    Captions,
    CameraBubble,
}

impl PanelAction {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "toggle_effects" => Some(Self::Effects),
            "toggle_recording" => Some(Self::Recording),
            "toggle_pause" => Some(Self::Pause),
            "toggle_typing" => Some(Self::Typing),
            "toggle_system_sound" => Some(Self::SystemSound),
            "toggle_captions" => Some(Self::Captions),
            "toggle_camera_bubble" => Some(Self::CameraBubble),
            _ => None,
        }
    }
}

/// Lit l'état courant puis l'envoie : l'instantané est donc toujours celui de l'instant de l'envoi.
fn send_current(read: impl FnOnce() -> PanelSnapshot, send: impl FnOnce(PanelSnapshot)) {
    send(read());
}

fn snapshot_of<R: Runtime>(controls: &MenuControls<R>) -> PanelSnapshot {
    PanelSnapshot {
        effects_active: controls.effects.is_active(),
        is_recording: controls.service.is_recording(),
        is_paused: controls.service.is_paused(),
        typing_enabled: controls.typing.is_enabled(),
        system_sound_enabled: controls.system_sound.is_enabled(),
        captions_enabled: controls.captions.is_enabled(),
        camera_checked: controls.camera.is_checked(),
    }
}

/// Envoie l'instantané au panneau (même caché : il est préchargé). À appeler après chaque
/// changement d'état. Sans effet tant que les contrôles de l'icône ne sont pas prêts.
pub fn publish<R: Runtime>(app: &AppHandle<R>) {
    let Some(controls) = app.try_state::<MenuControls<R>>() else {
        return;
    };
    send_current(
        || snapshot_of(&controls),
        |snapshot| {
            // Le panneau peut ne pas exister (protection impossible) : rien à prévenir alors.
            let _ = app.emit_to(PANEL_LABEL, EVENT_PANEL_STATE, snapshot);
        },
    );
}

/// L'état actuel, demandé par la page à son chargement.
#[tauri::command]
pub fn panel_snapshot(window: tauri::Window, app: AppHandle) -> Option<PanelSnapshot> {
    if window.label() != PANEL_LABEL {
        return None;
    }
    let controls = app.try_state::<MenuControls<tauri::Wry>>()?;
    Some(snapshot_of(&controls))
}

/// Une action du panneau. Refusée si elle ne vient pas de la fenêtre `panel` ou si son nom est inconnu.
#[tauri::command]
pub fn panel_action(
    window: tauri::Window,
    app: AppHandle,
    panel: State<'_, PanelWindow>,
    action: String,
) -> Result<(), String> {
    if window.label() != PANEL_LABEL {
        return Err("action refusée".to_string());
    }
    let action = PanelAction::parse(&action).ok_or("action inconnue")?;
    let Some(controls) = app.try_state::<MenuControls<tauri::Wry>>() else {
        return Ok(());
    };
    match action {
        PanelAction::Effects => toggle_effects(&app, &controls),
        PanelAction::Typing => toggle_typing(&app, &controls),
        PanelAction::SystemSound => toggle_system_sound(&app, &controls),
        PanelAction::Captions => toggle_captions(&app, &controls),
        PanelAction::CameraBubble => toggle_camera_bubble(&app, &controls),
        PanelAction::Pause => run_recording_action(&app, RecordingService::toggle_pause),
        PanelAction::Recording => toggle_recording(&app, &panel),
    }
    Ok(())
}

/// « Enregistrer » ou « Arrêter » : le panneau se ferme aussitôt. Un second clic parti avant la
/// fermeture trouve le panneau caché et est ignoré : un seul enregistrement, jamais un arrêt par erreur.
fn toggle_recording(app: &AppHandle, panel: &PanelWindow) {
    let Some(webview) = app.get_webview_window(PANEL_LABEL) else {
        return;
    };
    if !webview.is_visible().unwrap_or(false) {
        return;
    }
    // L'écran est celui retenu à l'ouverture : le curseur était alors sur l'écran de travail.
    let screen = panel.opened_screen();
    panel.hide(&webview);
    run_recording_action(app, move |service| service.toggle_on(screen));
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    #[test]
    fn unknown_action_is_refused() {
        assert_eq!(PanelAction::parse("rm_rf"), None);
        assert_eq!(PanelAction::parse(""), None);
        assert_eq!(
            PanelAction::parse("toggle_recording"),
            Some(PanelAction::Recording)
        );
        assert_eq!(
            PanelAction::parse("toggle_captions"),
            Some(PanelAction::Captions)
        );
        assert_eq!(
            PanelAction::parse("toggle_system_sound"),
            Some(PanelAction::SystemSound)
        );
        assert_eq!(
            PanelAction::parse("toggle_camera_bubble"),
            Some(PanelAction::CameraBubble)
        );
    }

    /// Un changement venu du raccourci, de la barre ou du panneau n'a qu'un chemin : il envoie
    /// l'instantané lu à cet instant, jamais un instantané plus ancien.
    #[test]
    fn snapshot_sent_after_each_change_shows_the_new_state() {
        let is_recording = AtomicBool::new(false);
        let sent = RefCell::new(Vec::new());
        let read = || PanelSnapshot {
            effects_active: true,
            is_recording: is_recording.load(Ordering::Relaxed),
            is_paused: false,
            typing_enabled: false,
            system_sound_enabled: false,
            captions_enabled: false,
            camera_checked: false,
        };
        for origin_starts in [true, false] {
            is_recording.store(origin_starts, Ordering::Relaxed);
            send_current(read, |snapshot| sent.borrow_mut().push(snapshot));
        }
        let states: Vec<bool> = sent.borrow().iter().map(|s| s.is_recording).collect();
        assert_eq!(states, [true, false]);
    }

    #[test]
    fn snapshot_is_sent_to_the_page_in_camel_case() {
        let json = serde_json::to_string(&PanelSnapshot {
            effects_active: true,
            is_recording: false,
            is_paused: false,
            typing_enabled: true,
            system_sound_enabled: true,
            captions_enabled: false,
            camera_checked: true,
        })
        .unwrap();
        assert_eq!(
            json,
            r#"{"effectsActive":true,"isRecording":false,"isPaused":false,"typingEnabled":true,"systemSoundEnabled":true,"captionsEnabled":false,"cameraChecked":true}"#
        );
    }
}
