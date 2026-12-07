// Les commandes que la page de la bulle appelle : la molette (la page n'envoie que le sens, c'est le
// cœur qui borne la taille, 120 à 400 px) et le rapport d'une webcam qui ne s'allume pas (la page
// n'envoie qu'un mot d'une liste fermée, jamais un message ni un code d'erreur).

use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::features::camera::CameraBubble;
use crate::features::camera::domain::camera_problem::CameraProblem;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;
use crate::features::camera::infrastructure::camera_warning_window::CameraWarningWindow;

/// Le sens d'un cran de molette : une liste fermée, jamais une taille donnée par la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WheelDirection {
    Grow,
    Shrink,
}

/// Les commandes de l'app restent ouvertes à toutes les fenêtres (voir `lib.rs`) : celle-ci
/// vérifie donc elle-même qu'elle vient de la bulle.
#[tauri::command]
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
