// L'état que montre le panneau de l'icône, et ce que le panneau peut demander.
//
// Le cœur construit UN instantané (effets, enregistrement, pause, frappe, son du PC, sous-titres,
// bulle caméra, micro choisi et micros branchés) et l'envoie à la fenêtre `panel` à chaque changement, d'où qu'il vienne (raccourci,
// barre, menu, panneau) : le panneau n'a aucun état métier, il affiche ce reçu. Les actions de la
// page forment une liste fermée ; toute autre est refusée.
//
// `PanelController` porte ces règles ; ses dépendances et son port d'envoi entrent à la construction.
// Les commandes Tauri de ce fichier ne sont que des adaptateurs qui le récupèrent dans l'état de l'app.

use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};

use super::panel_toggles::{PanelDeps, Publish};
use super::panel_window::PANEL_LABEL;
use super::recording_actions::RecordingOp;
use crate::features::overlay::Effect;
use crate::features::recording::MicrophoneEntry;
use crate::features::settings::infrastructure::settings_window::{
    EVENT_SETTINGS_STATE, SETTINGS_LABEL, SettingsView,
};

/// Événement reçu par la fenêtre `panel` : la charge est un `PanelView`.
const EVENT_PANEL_STATE: &str = "panel-state";
/// Événement léger de la jauge du micro : la charge est un nombre de 0 à 1. Il ne passe jamais par
/// l'instantané, qu'il faudrait sinon republier en entier 20 fois par seconde.
pub(super) const EVENT_MIC_LEVEL: &str = "panel-mic-level";

/// Ce que le panneau affiche, en un seul objet (traduit en JSON pour la page).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSnapshot {
    pub effects_active: bool,
    pub ring_enabled: bool,
    pub click_effects_enabled: bool,
    pub key_display_enabled: bool,
    pub spotlight_enabled: bool,
    pub is_recording: bool,
    pub is_paused: bool,
    pub typing_enabled: bool,
    pub system_sound_enabled: bool,
    pub captions_enabled: bool,
    pub camera_enabled: bool,
}

/// Ce que la page reçoit : l'instantané, plus ce qui ne dure que le temps d'une action de la bulle
/// caméra (l'interrupteur est alors désactivé). Le champ s'ajoute à côté de `PanelSnapshot`, qui reste l'état.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelView {
    #[serde(flatten)]
    pub snapshot: PanelSnapshot,
    pub camera_busy: bool,
    /// Les micros branchés (copie lue sans attente, rafraîchie sur un fil à part) et l'identifiant du
    /// micro choisi ; `None` : le micro par défaut de Windows.
    pub microphones: Vec<MicrophoneEntry>,
    /// La liste a été lue : avant, « aucun micro » veut dire « pas encore lue ».
    pub microphones_loaded: bool,
    pub microphone_id: Option<String>,
    /// Le nom du micro choisi, gardé même s'il est débranché (le panneau le montre « absent »).
    pub microphone_name: Option<String>,
    /// Le micro choisi n'est plus dans la liste : la voix ira au micro par défaut.
    pub microphone_missing: bool,
    /// Les préréglages (« Tutoriel » d'abord) et celui qui est actif : la liste déroulante en tête du panneau.
    pub presets: Vec<String>,
    pub active_preset: String,
    /// Un réglage a changé depuis le choix du préréglage actif : le panneau ajoute « (modifié) ».
    pub preset_modified: bool,
}

/// Les seules actions que la page peut demander ; son nom vient de la page, donc inconnu par défaut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelAction {
    Effects,
    Ring,
    ClickEffects,
    KeyDisplay,
    Spotlight,
    Recording,
    Pause,
    Typing,
    SystemSound,
    Captions,
    CameraBubble,
    Settings,
}

impl PanelAction {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "toggle_effects" => Some(Self::Effects),
            "toggle_ring" => Some(Self::Ring),
            "toggle_click_effects" => Some(Self::ClickEffects),
            "toggle_key_display" => Some(Self::KeyDisplay),
            "toggle_spotlight" => Some(Self::Spotlight),
            "toggle_recording" => Some(Self::Recording),
            "toggle_pause" => Some(Self::Pause),
            "toggle_typing" => Some(Self::Typing),
            "toggle_system_sound" => Some(Self::SystemSound),
            "toggle_captions" => Some(Self::Captions),
            "toggle_camera_bubble" => Some(Self::CameraBubble),
            "open_settings" => Some(Self::Settings),
            _ => None,
        }
    }
}

/// Port d'envoi : là où part l'instantané. Le réel émet vers la fenêtre `panel` ; les tests gardent
/// les envois dans une liste.
pub(super) trait PanelSink: Send + Sync {
    fn send(&self, view: PanelView);
}

/// Le port réel : émet l'instantané vers la fenêtre `panel`. Si elle n'existe pas (protection
/// impossible), il n'y a personne à prévenir.
pub(super) struct AppPanelSink<R: Runtime> {
    pub(super) app: AppHandle<R>,
}

impl<R: Runtime> PanelSink for AppPanelSink<R> {
    fn send(&self, view: PanelView) {
        // Les Réglages, s'ils sont ouverts, apprennent aussi si un enregistrement les ferme ou les rouvre.
        let settings = SettingsView {
            is_recording: view.snapshot.is_recording || view.snapshot.is_paused,
        };
        let _ = self
            .app
            .emit_to(SETTINGS_LABEL, EVENT_SETTINGS_STATE, settings);
        let _ = self.app.emit_to(PANEL_LABEL, EVENT_PANEL_STATE, view);
    }
}

/// Verrou dédié à la lecture puis à l'envoi : deux changements venus de deux fils ne partent pas dans
/// le désordre (un instantané ancien n'arrive pas après le récent). Jamais le verrou de la caméra.
static PUBLISH_LOCK: Mutex<()> = Mutex::new(());

/// Lit l'état courant puis l'envoie, sous `PUBLISH_LOCK` : l'instantané est celui de l'instant de l'envoi.
fn send_current<T>(read: impl FnOnce() -> T, send: impl FnOnce(T)) {
    let _order = PUBLISH_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    send(read());
}

/// Ce que le panneau change et publie : les actions de la page, et les changements venus du
/// raccourci, de la barre ou du menu. Clonable (les copies partagent les mêmes dépendances).
#[derive(Clone)]
pub(super) struct PanelController {
    pub(super) deps: Arc<dyn PanelDeps>,
    pub(super) sink: Arc<dyn PanelSink>,
}

impl PanelController {
    pub(super) fn new(deps: Arc<dyn PanelDeps>, sink: Arc<dyn PanelSink>) -> Self {
        Self { deps, sink }
    }

    /// L'état lu à l'instant de l'appel (la page le demande à son chargement).
    pub(super) fn view(&self) -> PanelView {
        self.deps.view()
    }

    /// Envoie l'instantané lu à l'instant de l'envoi. À appeler après chaque changement d'état.
    pub(super) fn publish(&self) {
        send_current(|| self.deps.view(), |view| self.sink.send(view));
    }

    /// Le moyen de publier depuis un autre fil (fin du travail de la bulle caméra, des sous-titres).
    pub(super) fn publisher(&self) -> Publish {
        let controller = self.clone();
        Arc::new(move || controller.publish())
    }

    /// Une action de la page : seules les actions de `PanelAction` existent.
    pub(super) fn dispatch(&self, action: PanelAction) {
        match action {
            PanelAction::Effects => self.toggle_effects(),
            PanelAction::Ring => self.toggle_effect(Effect::Ring),
            PanelAction::ClickEffects => self.toggle_effect(Effect::ClickEffects),
            PanelAction::KeyDisplay => self.toggle_effect(Effect::KeyDisplay),
            PanelAction::Spotlight => self.toggle_effect(Effect::Spotlight),
            PanelAction::Typing => self.toggle_typing(),
            PanelAction::SystemSound => self.toggle_system_sound(),
            PanelAction::Captions => self.toggle_captions(),
            PanelAction::CameraBubble => self.toggle_camera_bubble(),
            PanelAction::Pause => self.recording_later(RecordingOp::TogglePause),
            PanelAction::Recording => self.toggle_recording(),
            PanelAction::Settings => self.open_settings(),
        }
    }

    /// « Quitter Wouzz » : même chemin que l'entrée du menu de secours.
    pub(super) fn quit(&self) {
        self.deps.quit();
    }
}

/// Panneau ouvert : lance la jauge et la relecture de la liste (fil à part, une seule fois à la fois).
pub fn start_microphone_watch<R: Runtime>(app: &AppHandle<R>) {
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.start_microphone_watch();
    }
}

/// Panneau caché : jauge et relecture s'arrêtent. Ne bloque jamais (appelé par le gestionnaire de fenêtre).
pub fn stop_microphone_watch<R: Runtime>(app: &AppHandle<R>) {
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.stop_microphone_watch();
    }
}

/// Envoie l'instantané au panneau, s'il existe ; sans effet tant que les contrôles de l'icône ne sont
/// pas prêts. Appelé par la fenêtre du panneau à son ouverture.
pub fn publish<R: Runtime>(app: &AppHandle<R>) {
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.publish();
    }
}

/// L'état actuel, demandé par la page à son chargement. Sur le fil principal : rien ici ne prend
/// le verrou de la caméra.
#[tauri::command]
pub fn panel_snapshot(window: tauri::Window, app: AppHandle) -> Option<PanelView> {
    if window.label() != PANEL_LABEL {
        return None;
    }
    let controller = app.try_state::<PanelController>()?;
    Some(controller.view())
}

/// Une action du panneau. Refusée si elle ne vient pas de la fenêtre `panel` ou si son nom est inconnu.
#[tauri::command]
pub fn panel_action(window: tauri::Window, app: AppHandle, action: String) -> Result<(), String> {
    if window.label() != PANEL_LABEL {
        return Err("action refusée".to_string());
    }
    let action = PanelAction::parse(&action).ok_or("action inconnue")?;
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.dispatch(action);
    }
    Ok(())
}

/// Le micro choisi dans la liste déroulante : `None` pour « Micro par défaut de Windows », sinon
/// l'identifiant d'un micro de la liste. Refusé si la demande ne vient pas de la fenêtre `panel` ;
/// un identifiant inconnu est refusé par le cœur, qui republie alors l'état réel.
#[tauri::command]
pub fn panel_choose_microphone(
    window: tauri::Window,
    app: AppHandle,
    microphone_id: Option<String>,
) -> Result<(), String> {
    if window.label() != PANEL_LABEL {
        return Err("action refusée".to_string());
    }
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.choose_microphone(microphone_id.as_deref());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_action_is_refused() {
        assert_eq!(PanelAction::parse("rm_rf"), None);
        assert_eq!(PanelAction::parse(""), None);
        assert_eq!(
            PanelAction::parse("toggle_recording"),
            Some(PanelAction::Recording)
        );
        assert_eq!(PanelAction::parse("toggle_ring"), Some(PanelAction::Ring));
        assert_eq!(
            PanelAction::parse("toggle_click_effects"),
            Some(PanelAction::ClickEffects)
        );
        assert_eq!(
            PanelAction::parse("toggle_key_display"),
            Some(PanelAction::KeyDisplay)
        );
        assert_eq!(
            PanelAction::parse("toggle_spotlight"),
            Some(PanelAction::Spotlight)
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
            PanelAction::parse("open_settings"),
            Some(PanelAction::Settings)
        );
        assert_eq!(
            PanelAction::parse("toggle_camera_bubble"),
            Some(PanelAction::CameraBubble)
        );
    }

    #[test]
    fn snapshot_is_sent_to_the_page_in_camel_case() {
        let json = serde_json::to_string(&PanelSnapshot {
            effects_active: true,
            ring_enabled: true,
            click_effects_enabled: false,
            key_display_enabled: true,
            spotlight_enabled: false,
            is_recording: false,
            is_paused: false,
            typing_enabled: true,
            system_sound_enabled: true,
            captions_enabled: false,
            camera_enabled: true,
        })
        .unwrap();
        assert_eq!(
            json,
            r#"{"effectsActive":true,"ringEnabled":true,"clickEffectsEnabled":false,"keyDisplayEnabled":true,"spotlightEnabled":false,"isRecording":false,"isPaused":false,"typingEnabled":true,"systemSoundEnabled":true,"captionsEnabled":false,"cameraEnabled":true}"#
        );
    }

    /// La page reçoit l'instantané à plat, avec `cameraBusy` à côté de `cameraEnabled`.
    #[test]
    fn view_sent_to_the_page_tells_when_the_camera_is_busy() {
        let json = serde_json::to_string(&PanelView {
            snapshot: PanelSnapshot {
                effects_active: true,
                ring_enabled: true,
                click_effects_enabled: true,
                key_display_enabled: true,
                spotlight_enabled: true,
                is_recording: false,
                is_paused: false,
                typing_enabled: false,
                system_sound_enabled: false,
                captions_enabled: false,
                camera_enabled: true,
            },
            camera_busy: true,
            microphones: vec![MicrophoneEntry {
                id: "usb-1".to_string(),
                name: "Rode NT-USB".to_string(),
            }],
            microphones_loaded: true,
            microphone_id: Some("usb-1".to_string()),
            microphone_name: Some("Rode NT-USB".to_string()),
            microphone_missing: false,
            presets: vec!["Tutoriel".to_string(), "Formation en salle".to_string()],
            active_preset: "Tutoriel".to_string(),
            preset_modified: true,
        })
        .unwrap();
        assert_eq!(
            json,
            r#"{"effectsActive":true,"ringEnabled":true,"clickEffectsEnabled":true,"keyDisplayEnabled":true,"spotlightEnabled":true,"isRecording":false,"isPaused":false,"typingEnabled":false,"systemSoundEnabled":false,"captionsEnabled":false,"cameraEnabled":true,"cameraBusy":true,"microphones":[{"id":"usb-1","name":"Rode NT-USB"}],"microphonesLoaded":true,"microphoneId":"usb-1","microphoneName":"Rode NT-USB","microphoneMissing":false,"presets":["Tutoriel","Formation en salle"],"activePreset":"Tutoriel","presetModified":true}"#
        );
    }
}
