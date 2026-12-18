// Les commandes que la page de la bulle appelle : la molette (la page n'envoie que le sens, c'est le
// cœur qui borne la taille, 120 à 800 px) et le rapport d'une webcam qui ne s'allume pas (la page
// n'envoie qu'un mot d'une liste fermée, jamais un message ni un code d'erreur).

use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::features::camera::CameraBubble;
use crate::features::camera::domain::camera_problem::CameraProblem;
use crate::features::camera::infrastructure::bubble_look::BubbleLook;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;
use crate::features::camera::infrastructure::camera_warning_window::CameraWarningWindow;
use crate::features::recording::infrastructure::toast_notifier::ToastNotifier;
use crate::features::recording::{Notice, Notifier};
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::settings_window::SETTINGS_LABEL;

/// Le sens d'un cran de molette : une liste fermée, jamais une taille donnée par la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WheelDirection {
    Grow,
    Shrink,
}

/// Les commandes de l'app restent ouvertes à toutes les fenêtres (voir `lib.rs`) : celle-ci
/// vérifie donc elle-même qu'elle vient de la bulle. Sur un fil à part (`async`) : redimensionner pose la
/// fenêtre, ce qui peut attendre le zoom en direct, lequel attend à son tour le fil principal.
#[tauri::command(async)]
pub fn resize_camera_bubble(
    window: tauri::WebviewWindow,
    camera: State<CameraBubble>,
    direction: WheelDirection,
) -> Result<(), String> {
    if window.label() != CAMERA_BUBBLE_LABEL {
        return Err("commande réservée à la bulle caméra".to_string());
    }
    camera
        .resize(direction == WheelDirection::Grow)
        .inspect_err(|reason| eprintln!("bulle caméra : {reason}"))
        .map_err(|_| "la bulle n'a pas pu être redimensionnée".to_string())
}

/// La taille de la bulle pour la jauge des Réglages, à l'ouverture de la rubrique. Réservée aux Réglages.
#[tauri::command(async)]
pub fn camera_bubble_size(
    window: tauri::WebviewWindow,
    camera: State<CameraBubble>,
) -> Result<u32, String> {
    if window.label() != SETTINGS_LABEL {
        return Err("commande réservée aux Réglages".to_string());
    }
    Ok(camera.size())
}

/// La jauge « Taille » : la page n'envoie qu'un nombre, le cœur le borne (120 à 800 px) et rend la taille
/// réelle. Réservée aux Réglages ; permise pendant un enregistrement (comme la molette). `async` : poser la
/// fenêtre peut attendre le zoom en direct.
#[tauri::command(async)]
pub fn set_camera_bubble_size(
    window: tauri::WebviewWindow,
    camera: State<CameraBubble>,
    diameter: u32,
) -> Result<u32, String> {
    if window.label() != SETTINGS_LABEL {
        return Err("commande réservée aux Réglages".to_string());
    }
    camera
        .set_size(diameter)
        .inspect_err(|reason| eprintln!("bulle caméra : {reason}"))
        .map_err(|_| "la taille de la bulle n'a pas pu être réglée".to_string())
}

/// La webcam n'a pas pu s'allumer (ou s'est débranchée) : la bulle se ferme, l'interrupteur « Bulle
/// caméra » revient sur coupé et une fenêtre protégée de la capture le dit. Le travail part sur un fil à part : montrer le
/// message crée une WebView2, ce qui bloque le fil principal.
#[tauri::command]
pub fn report_camera_problem(
    window: tauri::WebviewWindow,
    app: AppHandle,
    camera: State<CameraBubble>,
    warning: State<CameraWarningWindow>,
    problem: CameraProblem,
) -> Result<(), String> {
    if window.label() != CAMERA_BUBBLE_LABEL {
        return Err("commande réservée à la bulle caméra".to_string());
    }
    let (camera, warning) = (camera.inner().clone(), warning.inner().clone());
    std::thread::spawn(move || {
        if !camera.give_up() {
            return;
        }
        crate::features::tray::refresh_camera_switch(&app);
        if let Err(reason) = warning.show(problem) {
            eprintln!("message de la caméra : {reason}");
        }
    });
    Ok(())
}

/// La forme, la caméra voulues et le plein écran réel, lus par la page à son ouverture (puis par l'événement
/// `bubble-look`). Les Réglages décident ; la page ne choisit rien.
#[tauri::command]
pub fn bubble_look(
    window: tauri::WebviewWindow,
    camera: State<CameraBubble>,
) -> Result<BubbleLook, String> {
    if window.label() != CAMERA_BUBBLE_LABEL {
        return Err("commande réservée à la bulle caméra".to_string());
    }
    Ok(camera.look())
}

/// La caméra choisie n'est pas branchée : la bulle a pris la caméra par défaut, et le créateur en est
/// prévenu par une notification. Le nom vient des Réglages, pas de la page (qui n'envoie rien).
#[tauri::command]
pub fn report_camera_choice_missing(
    window: tauri::WebviewWindow,
    app: AppHandle,
    settings: State<SettingsService>,
) -> Result<(), String> {
    if window.label() != CAMERA_BUBBLE_LABEL {
        return Err("commande réservée à la bulle caméra".to_string());
    }
    if let Some(name) = settings.camera_device() {
        ToastNotifier::new(app).notify(Notice::ChosenCameraMissing { name });
    }
    Ok(())
}
