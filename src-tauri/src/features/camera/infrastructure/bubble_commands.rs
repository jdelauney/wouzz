// La commande que la page de la bulle appelle à la molette. La page n'envoie que le sens : c'est le
// cœur qui borne la taille (120 à 400 px) et redimensionne.

use serde::Deserialize;
use tauri::State;

use crate::features::camera::CameraBubble;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;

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
