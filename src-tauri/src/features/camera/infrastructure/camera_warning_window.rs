// La fenêtre « camera-warning » : le message « aucune caméra », « caméra occupée » ou « accès
// refusé », montré quand la bulle n'a pas pu allumer la webcam. Son contenu est en React
// (`src/app/camera-warning/`) ; ce fichier la crée, la protège de la capture et l'ouvre vers les
// paramètres de la caméra de Windows.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; si elle ne peut l'être, elle ne s'ouvre pas (le message n'ira
// jamais dans la vidéo) et la raison technique va au journal.

use std::borrow::Cow;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::{Manager, State};
use windows::core::w;

use crate::features::camera::domain::camera_problem::CameraProblem;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::mic_warning_window::open_settings_page;
use crate::features::recording::infrastructure::system_context;

pub const CAMERA_WARNING_LABEL: &str = "camera-warning";

// Une boîte de dialogue : le texte le plus long (accès refusé) tient dans cette hauteur.
const CAMERA_WARNING_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(CAMERA_WARNING_LABEL),
    width: 460.0,
    height: 320.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Une destruction de fenêtre n'est pas instantanée : on attend un peu avant de recréer le même nom.
const GONE_POLL: Duration = Duration::from_millis(25);
const GONE_POLL_COUNT: u32 = 40;

/// Adaptateur Tauri du message d'erreur de la caméra. Une copie est gérée par Tauri : les commandes
/// de la fenêtre y trouvent le message en cours.
#[derive(Clone)]
pub struct CameraWarningWindow {
    controls: ControlWindows,
    problem: Arc<Mutex<Option<CameraProblem>>>,
}

impl CameraWarningWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            problem: Arc::new(Mutex::new(None)),
        }
    }

    fn problem(&self) -> MutexGuard<'_, Option<CameraProblem>> {
        self.problem.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Montre le message (en remplaçant un message déjà ouvert). Bloque le temps de charger la
    /// page : à appeler hors du fil principal.
    pub fn show(&self, problem: CameraProblem) -> Result<(), String> {
        *self.problem() = Some(problem);
        self.close();
        self.wait_until_gone();
        let monitor = system_context::screen_under_cursor()
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour le message de la caméra")?;
        let window = self
            .controls
            .open_hidden(&CAMERA_WARNING_WINDOW, &monitor)?;
        self.controls
            .show_when_ready(&window, CAMERA_WARNING_LABEL)?;
        // Le focus sur la fenêtre : Entrée valide « Fermer », Échap ferme.
        window
            .set_focus()
            .map_err(|error| format!("focus du message de la caméra : {error}"))
    }

    pub fn close(&self) {
        if let Some(window) = self.controls.app.get_webview_window(CAMERA_WARNING_LABEL) {
            let _ = window.destroy();
        }
    }

    fn wait_until_gone(&self) {
        for _ in 0..GONE_POLL_COUNT {
            if self
                .controls
                .app
                .get_webview_window(CAMERA_WARNING_LABEL)
                .is_none()
            {
                return;
            }
            thread::sleep(GONE_POLL);
        }
    }
}

/// Seule la fenêtre du message peut appeler ces commandes ; son nom vient de Tauri, jamais de la page.
fn is_camera_warning(window: &tauri::Window) -> bool {
    window.label() == CAMERA_WARNING_LABEL
}

/// Quel message afficher ; `None` sans message en cours (ou depuis une autre fenêtre).
#[tauri::command]
pub fn camera_warning_problem(
    window: tauri::Window,
    warning: State<'_, CameraWarningWindow>,
) -> Option<CameraProblem> {
    if !is_camera_warning(&window) {
        return None;
    }
    *warning.problem()
}

/// « Fermer » (ou Échap).
#[tauri::command]
pub fn close_camera_warning(window: tauri::Window, warning: State<'_, CameraWarningWindow>) {
    if is_camera_warning(&window) {
        warning.close();
    }
}

/// « Ouvrir les paramètres de la caméra » : ouvre la page de confidentialité de la caméra de
/// Windows, puis ferme le message (le créateur réactive l'interrupteur « Bulle caméra » une fois l'accès donné).
#[tauri::command]
pub fn open_camera_settings(window: tauri::Window, warning: State<'_, CameraWarningWindow>) {
    if !is_camera_warning(&window) {
        return;
    }
    if let Err(reason) = open_settings_page(w!("ms-settings:privacy-webcam")) {
        eprintln!("message de la caméra : {reason}");
    }
    warning.close();
}
