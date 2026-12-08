// La création de la fenêtre « camera-bubble » : cachée, sans bordure, transparente, au premier plan, sans
// focus (la bulle ne vole pas les touches du créateur). Sortie de `bubble_window.rs` pour le garder court.
//
// Webcam sans demande : WebView2 afficherait sa propre demande « utiliser la caméra » dans une bulle
// de 200 px, donc dans la vidéo. La bulle a son propre dossier de données WebView2 (obligatoire dès
// que les arguments du navigateur diffèrent de ceux des autres fenêtres) et deux arguments qui
// acceptent d'office la demande ; l'accès réel reste soumis aux paramètres de confidentialité de Windows.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::features::camera::domain::bubble_placement::DEFAULT_DIAMETER;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;

/// Sous-dossier des données locales de l'app réservé à la WebView2 de la bulle.
const DATA_FOLDER: &str = "camera-bubble-webview";

/// Les arguments par défaut de Tauri (écrasés dès qu'on en donne) plus l'acceptation d'office de
/// la caméra, pour que WebView2 n'affiche pas sa demande dans la bulle (elle serait dans la vidéo) :
/// `use-fake-ui-for-media-stream` (documenté par Microsoft) et `auto-accept-camera-and-microphone-capture`
/// (celui que Microsoft recommande ; il accepte aussi le micro, jamais demandé : `audio: false`).
/// Le choix entre les deux se confirmera au test sur le PC.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --use-fake-ui-for-media-stream --auto-accept-camera-and-microphone-capture";

/// Crée la fenêtre de la bulle, cachée. Bloque le temps de créer la WebView2 : hors du fil principal.
pub(super) fn build_hidden(app: &AppHandle) -> Result<WebviewWindow, String> {
    let data_directory = app
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("dossier de données de la bulle caméra : {error}"))?
        .join(DATA_FOLDER);
    WebviewWindowBuilder::new(
        app,
        CAMERA_BUBBLE_LABEL,
        WebviewUrl::App("index.html".into()),
    )
    .title("Wouzz")
    .inner_size(f64::from(DEFAULT_DIAMETER), f64::from(DEFAULT_DIAMETER))
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .resizable(false)
    .always_on_top(true)
    .skip_taskbar(true)
    // Ni focus à la création ni au clic : la bulle ne vole pas les touches du créateur.
    .focused(false)
    .focusable(false)
    .visible(false)
    .data_directory(data_directory)
    .additional_browser_args(BROWSER_ARGS)
    .build()
    .map_err(|error| format!("création de la bulle caméra : {error}"))
}
