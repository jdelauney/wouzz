// La création de la fenêtre « camera-bubble » : cachée, sans bordure, transparente, au premier plan, sans
// focus (la bulle ne vole pas les touches du créateur). Sortie de `bubble_window.rs` pour le garder court.
//
// Webcam sans demande : WebView2 afficherait sa propre demande « utiliser la caméra » dans une bulle
// de 200 px, donc dans la vidéo. La bulle a son propre dossier de données WebView2 (obligatoire dès
// que les arguments du navigateur diffèrent de ceux des autres fenêtres) et deux arguments qui
// acceptent d'office la demande ; l'accès réel reste soumis aux paramètres de confidentialité de Windows.

use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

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

/// Origines de l'application empaquetée : `http://tauri.localhost` sous Windows, `tauri://localhost` ailleurs.
const PACKAGED_ORIGINS: [(&str, &str); 2] = [("http", "tauri.localhost"), ("tauri", "localhost")];

/// Règle pure : la bulle ne navigue que vers l'application elle-même. `dev_origin` est l'adresse de
/// développement (`devUrl`), donnée seulement en debug ; en production, seule l'origine empaquetée compte.
fn is_app_address(url: &Url, dev_origin: Option<&Url>) -> bool {
    let is_packaged = PACKAGED_ORIGINS
        .iter()
        .any(|&(scheme, host)| url.scheme() == scheme && url.host_str() == Some(host));
    let is_dev = dev_origin.is_some_and(|dev| {
        url.scheme() == dev.scheme()
            && url.host_str() == dev.host_str()
            && url.port_or_known_default() == dev.port_or_known_default()
    });
    is_packaged || is_dev
}

/// La garde de navigation de la bulle, qui a la caméra et le micro : un lien ou une redirection hors de
/// l'application est refusé. En debug, l'adresse de développement est lue dans `tauri.conf.json`.
fn only_app_addresses(app: &AppHandle) -> impl Fn(&Url) -> bool + Send + 'static {
    let dev_origin = if cfg!(debug_assertions) {
        app.config().build.dev_url.clone()
    } else {
        None
    };
    move |url: &Url| is_app_address(url, dev_origin.as_ref())
}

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
    .on_navigation(only_app_addresses(app))
    .build()
    .map_err(|error| format!("création de la bulle caméra : {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(text: &str) -> Url {
        Url::parse(text).expect("adresse de test")
    }

    #[test]
    fn the_packaged_application_is_allowed() {
        assert!(is_app_address(
            &address("http://tauri.localhost/index.html"),
            None
        ));
        assert!(is_app_address(
            &address("tauri://localhost/index.html"),
            None
        ));
    }

    #[test]
    fn other_addresses_are_refused() {
        for text in [
            "https://example.com/",
            "http://tauri.localhost.example.com/",
            "https://tauri.localhost/",
            "http://localhost:1420/",
            "file:///C:/Windows/win.ini",
        ] {
            assert!(
                !is_app_address(&address(text), None),
                "{text} doit être refusée"
            );
        }
    }

    #[test]
    fn the_dev_address_is_allowed_only_when_given() {
        let dev = address("http://localhost:1420/");
        assert!(is_app_address(
            &address("http://localhost:1420/index.html"),
            Some(&dev)
        ));
        assert!(!is_app_address(
            &address("http://localhost:1421/"),
            Some(&dev)
        ));
        assert!(!is_app_address(&address("http://localhost:1420/"), None));
    }
}
