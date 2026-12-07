// Les commandes des rubriques « Bulle caméra » (la caméra utilisée) et « Enregistrement » (le dossier des
// vidéos). Ces deux réglages sont des textes : ils ne passent pas par `apply_setting`. Comme les autres
// commandes des Réglages, elles n'obéissent qu'à la fenêtre `settings`, jamais pendant un enregistrement.
// Le chemin du dossier vient de la boîte « Choisir un dossier » que le cœur ouvre : la page ne l'envoie
// jamais (S5). Commandes asynchrones : ni la liste des caméras ni la boîte ne passent par le fil principal.

use serde::Serialize;
use tauri::State;

use super::appearance_commands::{apply_bubble_look, ensure_allowed, save_failed};
use super::folder_picker::{FolderPickerGate, choose_on_own_thread};
use crate::features::camera::CameraBubble;
use crate::features::camera::infrastructure::camera_list::list_cameras_off_main_thread;
use crate::features::recording::RecordingService;
use crate::features::settings::SettingsService;
use crate::features::settings::domain::camera_appearance::is_valid_camera_name;
use crate::features::settings::domain::video_folder_choice::{
    ALREADY_OPEN_MESSAGE, DIALOG_FAILED_MESSAGE,
};

const REFUSED_CAMERA_MESSAGE: &str = "Cette caméra n'a pas pu être choisie.";
const RECORDING_STARTED_MESSAGE: &str = "Arrêtez l'enregistrement pour régler les effets.";

/// Ce que la page reçoit : les caméras branchées et celle qui est choisie (`None` : la caméra par défaut).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CameraChoices {
    pub cameras: Vec<String>,
    pub chosen: Option<String>,
}

/// Les caméras branchées (lues par Media Foundation sur un fil à part) et le choix en cours.
#[tauri::command]
pub async fn camera_choices(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<CameraChoices, String> {
    ensure_allowed(&window, &recording)?;
    Ok(CameraChoices {
        cameras: list_cameras_off_main_thread().await,
        chosen: settings.camera_device(),
    })
}

/// Choisit la caméra de la bulle par son nom (`None` : la caméra par défaut). Gardé aussitôt ; la bulle
/// ouverte rouvre la caméra voulue.
#[tauri::command]
pub async fn choose_camera(
    window: tauri::Window,
    name: Option<String>,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
    camera: State<'_, CameraBubble>,
) -> Result<Option<String>, String> {
    ensure_allowed(&window, &recording)?;
    if name
        .as_deref()
        .is_some_and(|name| !is_valid_camera_name(name))
    {
        return Err(REFUSED_CAMERA_MESSAGE.to_string());
    }
    settings
        .save_camera_device(name.clone())
        .map_err(save_failed)?;
    apply_bubble_look(&camera);
    Ok(name)
}

/// Le dossier des vidéos choisi (`None` : `Vidéos\Wouzz`), à l'ouverture de la rubrique.
#[tauri::command]
pub async fn video_folder_view(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<Option<String>, String> {
    ensure_allowed(&window, &recording)?;
    Ok(settings
        .video_folder()
        .map(|folder| folder.to_string_lossy().into_owned()))
}

/// Ouvre la boîte « Choisir un dossier » de Windows au-dessus des Réglages, sur un fil à part, puis garde
/// le dossier s'il est inscriptible. `Ok(None)` : la personne a annulé. Refusé : un message sans chemin,
/// l'ancien dossier est gardé.
#[tauri::command]
pub async fn pick_video_folder(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
    gate: State<'_, FolderPickerGate>,
) -> Result<Option<String>, String> {
    ensure_allowed(&window, &recording)?;
    let guard = gate
        .try_open()
        .ok_or_else(|| ALREADY_OPEN_MESSAGE.to_string())?;
    // La poignée de la fenêtre vient de Tauri, jamais de la page.
    let owner = window.hwnd().ok().map(|handle| handle.0 as isize);
    let outcome = choose_on_own_thread(owner, guard)
        .recv()
        .await
        .ok_or_else(|| DIALOG_FAILED_MESSAGE.to_string())?;
    let folder = match outcome {
        Ok(Some(folder)) => folder,
        Ok(None) => return Ok(None),
        Err(refused) => return Err(refused.message().to_string()),
    };
    // Un enregistrement a pu démarrer pendant que la boîte était ouverte : rien ne change alors.
    ensure_allowed(&window, &recording).map_err(|_| RECORDING_STARTED_MESSAGE.to_string())?;
    let text = folder.to_string_lossy().into_owned();
    settings
        .save_video_folder(Some(text.clone()))
        .map_err(save_failed)?;
    Ok(Some(text))
}
