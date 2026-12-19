// La fenêtre « settings » : les Réglages des effets. Son contenu est en React (`src/features/settings/`) ;
// ce fichier la crée, la protège de la capture, la montre quand son contenu est prêt, et la ferme.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; les Réglages n'apparaissent jamais dans une vidéo.
// Créer une WebView2 bloque le fil qui la crée : l'ouverture part toujours sur un fil à part, jamais
// depuis le fil principal (menu de l'icône, commande Tauri). Elle est détruite à la fermeture : aucune
// WebView ne reste en mémoire tant que les Réglages ne servent pas.

use std::borrow::Cow;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde::Serialize;
use tauri::{AppHandle, Manager, Monitor, State, WebviewWindow};

use super::preset_commands::live_settings;
use crate::features::recording::RecordingService;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::settings::SettingsService;
use crate::features::settings::preset_service::PresetService;

pub const SETTINGS_LABEL: &str = "settings";
/// Événement reçu par la fenêtre : la charge est un `SettingsView`, renvoyé à chaque changement
/// d'état de l'enregistrement.
pub const EVENT_SETTINGS_STATE: &str = "settings-state";

/// Largeur d'origine (760) agrandie de 30 % : les contrôles et la liste de tailles respirent.
const SETTINGS_WIDTH: f64 = 988.0;
/// Hauteur qui montre tout le menu sans défilement : 670 = titre 44 + menu 588 + pied 36 + bordure 2,
/// plus 10 de marge d'échelle d'écran. Une rubrique de plus demande 48 de plus.
const SETTINGS_HEIGHT: f64 = 680.0;
/// Marge gardée sous la zone de travail de l'écran (points logiques), pour ne jamais coller au bord.
const SCREEN_MARGIN: f64 = 32.0;

const SETTINGS_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(SETTINGS_LABEL),
    width: SETTINGS_WIDTH,
    height: SETTINGS_HEIGHT,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Ce que la page des Réglages sait de Wouzz : seulement si un enregistrement tient les réglages fermés.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub is_recording: bool,
}

/// Hauteur des Réglages (points logiques) : la visée, réduite si la zone de travail est plus basse.
fn fitted_height(work_area_height: f64) -> f64 {
    SETTINGS_HEIGHT.min(work_area_height - SCREEN_MARGIN)
}

/// Largeur des Réglages (points logiques) : la visée, réduite si la zone de travail est plus étroite.
fn fitted_width(work_area_width: f64) -> f64 {
    SETTINGS_WIDTH.min(work_area_width - SCREEN_MARGIN)
}

fn work_area_height(monitor: &Monitor) -> f64 {
    f64::from(monitor.work_area().size.height) / monitor.scale_factor()
}

fn work_area_width(monitor: &Monitor) -> f64 {
    f64::from(monitor.work_area().size.width) / monitor.scale_factor()
}

/// Adaptateur Tauri des Réglages. Une copie est gérée par Tauri : le panneau et le menu de secours
/// l'ouvrent, le démarrage d'un enregistrement la ferme.
#[derive(Clone)]
pub struct SettingsWindow {
    controls: ControlWindows,
    /// Une seule création à la fois : deux clics rapides ne font pas deux fenêtres.
    creating: Arc<Mutex<()>>,
}

impl SettingsWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            creating: Arc::new(Mutex::new(())),
        }
    }

    /// Ouvre les Réglages, ou ramène au premier plan ceux qui sont déjà ouverts. Rend la main aussitôt.
    pub fn open(&self) {
        let this = self.clone();
        thread::spawn(move || this.open_now());
    }

    /// Ferme les Réglages s'ils sont ouverts ; les valeurs déjà réglées restent. Ne bloque jamais.
    pub fn close(&self) {
        if let Some(window) = self.controls.app.get_webview_window(SETTINGS_LABEL) {
            save_changed_in_background(self.controls.app.clone());
            let _ = window.destroy();
        }
    }

    fn open_now(&self) {
        let _creation = self.creating.lock().unwrap_or_else(PoisonError::into_inner);
        let opened = match self.controls.app.get_webview_window(SETTINGS_LABEL) {
            Some(window) => bring_to_front(&window),
            None => self.create_and_show(),
        };
        if let Err(reason) = opened {
            log_failure(&reason);
        }
    }

    fn create_and_show(&self) -> Result<(), String> {
        let monitor = self
            .controls
            .app
            .primary_monitor()
            .ok()
            .flatten()
            .ok_or("aucun écran trouvé pour les Réglages")?;
        let spec = WindowSpec {
            width: fitted_width(work_area_width(&monitor)),
            height: fitted_height(work_area_height(&monitor)),
            ..SETTINGS_WINDOW
        };
        let window = self.controls.open_hidden(&spec, &monitor)?;
        // Montrée seulement une fois la page chargée : jamais de fenêtre vide.
        self.controls.show_when_ready(&window, SETTINGS_LABEL)?;
        window.set_focus().map_err(|error| error.to_string())
    }
}

fn bring_to_front(window: &WebviewWindow) -> Result<(), String> {
    window.unminimize().map_err(|error| error.to_string())?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

/// Seule la fenêtre des Réglages peut utiliser ses commandes ; son nom vient de Tauri, jamais de la page.
fn is_settings(window: &tauri::Window) -> bool {
    window.label() == SETTINGS_LABEL
}

/// Ce que la page demande à son ouverture : un enregistrement est-il en cours ? Lu sans attente
/// (cette commande tourne sur le fil principal, qu'un démarrage ou un arrêt ne doit pas bloquer).
#[tauri::command]
pub fn settings_state(
    window: tauri::Window,
    service: State<'_, RecordingService>,
) -> Option<SettingsView> {
    if !is_settings(&window) {
        return None;
    }
    let flags = service.recording_flags_now();
    Some(SettingsView {
        is_recording: flags.is_recording || flags.is_paused,
    })
}

/// La croix et Échap des Réglages. Asynchrone : `destroy` ne s'attend pas lui-même sur le fil principal.
#[tauri::command]
pub async fn close_settings(window: tauri::Window, app: AppHandle) {
    if !is_settings(&window) {
        return;
    }
    if let Some(webview) = app.get_webview_window(SETTINGS_LABEL) {
        save_changed_in_background(app.clone());
        if let Err(error) = webview.destroy() {
            log_failure(&format!("fermeture impossible : {error}"));
        }
    }
}

/// Seule la raison technique va au journal ; le créateur garde le panneau et le menu de secours.
fn log_failure(reason: &str) {
    eprintln!("réglages : {reason}");
}

/// Écrit, sur un fil à part, les valeurs d'apparence restées en mémoire à la fermeture (en plein geste,
/// le curseur n'a pas été relâché) ; rien n'est écrit si rien n'a changé. Le disque est lent : jamais
/// sur le fil qui ferme la fenêtre.
fn save_changed_in_background(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name("ecriture-reglages".to_string())
        .spawn(move || {
            let settings = app.state::<SettingsService>();
            if let Err(error) = settings.save_appearance_if_changed() {
                log_failure(&format!("écriture impossible : {error}"));
            }
            app.state::<PresetService>()
                .keep_modified_flag(&settings, &live_settings(&app));
        });
    if let Err(error) = spawned {
        log_failure(&format!("écriture impossible : {error}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tall_screen_keeps_the_target_height() {
        assert_eq!(fitted_height(1000.0), 680.0);
    }

    #[test]
    fn small_screen_shrinks_the_window_and_keeps_the_margin() {
        assert_eq!(fitted_height(485.0), 453.0);
    }

    #[test]
    fn wide_screen_keeps_the_target_width() {
        assert_eq!(fitted_width(1920.0), 988.0);
    }

    #[test]
    fn narrow_screen_shrinks_the_window_and_keeps_the_margin() {
        assert_eq!(fitted_width(800.0), 768.0);
    }

    #[test]
    fn state_is_sent_to_the_page_in_camel_case() {
        let json = serde_json::to_string(&SettingsView { is_recording: true }).unwrap();
        assert_eq!(json, r#"{"isRecording":true}"#);
    }
}
