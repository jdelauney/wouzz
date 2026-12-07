// Les commandes Tauri de la fenêtre « caption-model » : son état, « Télécharger », « Annuler ». Elles
// ne répondent qu'à cette fenêtre (son nom vient de Tauri, jamais de la page) et délèguent à
// `CaptionModelWindow`, qui garde la session et le téléchargement.

use tauri::State;

use super::model_window::{CAPTION_MODEL_LABEL, CaptionModelWindow, DialogState};

/// Seule la fenêtre du modèle peut appeler ces commandes ; son nom vient de Tauri, jamais de la page.
fn is_caption_model(window: &tauri::Window) -> bool {
    window.label() == CAPTION_MODEL_LABEL
}

/// L'état à afficher ; `None` sans fenêtre en cours (ou appel d'une autre fenêtre).
#[tauri::command]
pub fn caption_model_state(
    window: tauri::Window,
    model: State<'_, CaptionModelWindow>,
) -> Option<DialogState> {
    if !is_caption_model(&window) {
        return None;
    }
    model.state()
}

/// « Télécharger » : lance le téléchargement annoncé.
#[tauri::command]
pub fn start_caption_model_download(window: tauri::Window, model: State<'_, CaptionModelWindow>) {
    if is_caption_model(&window) {
        model.start_download();
    }
}

/// « Annuler » (annonce ou téléchargement), « Fermer » (message) ou Échap.
#[tauri::command]
pub fn cancel_caption_model(window: tauri::Window, model: State<'_, CaptionModelWindow>) {
    if is_caption_model(&window) {
        model.cancel();
    }
}
