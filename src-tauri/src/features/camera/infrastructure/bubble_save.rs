// Garder la place de la bulle caméra dans `settings.json` : une écriture seulement si la bulle est partie de
// la dernière place gardée.

use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Manager};

use crate::features::camera::domain::bubble_placement::BubblePlace;
use crate::features::camera::infrastructure::bubble_frame::BubbleFrame;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;
use crate::features::settings::SettingsService;

/// Écrit la place dans les réglages si la bulle a bougé depuis la dernière fois. Sans fenêtre
/// (déjà fermée) ou en plein écran (jamais gardé), ne fait rien.
pub(super) fn save_if_moved(
    app: &AppHandle,
    frame: &BubbleFrame,
    last_saved: &Mutex<Option<BubblePlace>>,
) {
    let Some(place) = app
        .get_webview_window(CAMERA_BUBBLE_LABEL)
        .and_then(|window| frame.read_place(&window))
        .and_then(|place| frame.place_to_keep(place))
    else {
        return;
    };
    let mut last_saved = last_saved.lock().unwrap_or_else(PoisonError::into_inner);
    if *last_saved == Some(place) {
        return;
    }
    let Some(settings) = app.try_state::<SettingsService>() else {
        return;
    };
    match settings.save_camera_bubble(place) {
        Ok(()) => *last_saved = Some(place),
        Err(error) => eprintln!("place de la bulle caméra non gardée : {error}"),
    }
}
