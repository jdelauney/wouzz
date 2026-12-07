// La fenêtre « camera-bubble » : le médaillon rond de la webcam. Son contenu est en React
// (`src/app/camera-bubble/`), qui lit la webcam par `getUserMedia` ; ce fichier la crée, l'arrondit
// et la pose.
//
// Règle du projet, à l'inverse des fenêtres de contrôle : la bulle n'est JAMAIS protégée de la
// capture (`set_content_protected` n'est pas appelé), puisque la vidéo doit la montrer. Elle ne prend
// pas le focus : le créateur continue de taper dans son application.
//
// Webcam sans demande : WebView2 afficherait sa propre demande « utiliser la caméra » dans une bulle
// de 200 px, donc dans la vidéo. La bulle a son propre dossier de données WebView2 (obligatoire dès
// que les arguments du navigateur diffèrent de ceux des autres fenêtres) et deux arguments qui
// acceptent d'office la demande ; l'accès réel reste soumis aux paramètres de confidentialité de Windows.

use tauri::{
    AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CreateEllipticRgn, DeleteObject, HGDIOBJ, SetWindowRgn};

use crate::features::camera::domain::bubble_placement::{
    DEFAULT_DIAMETER, WorkArea, default_position,
};

pub const CAMERA_BUBBLE_LABEL: &str = "camera-bubble";

/// Sous-dossier des données locales de l'app réservé à la WebView2 de la bulle.
const DATA_FOLDER: &str = "camera-bubble-webview";

/// Les arguments par défaut de Tauri (écrasés dès qu'on en donne) plus l'acceptation d'office de
/// la caméra : `use-fake-ui-for-media-stream` (documenté par Microsoft) et
/// `auto-accept-camera-and-microphone-capture` (celui que Microsoft recommande en second choix).
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --use-fake-ui-for-media-stream --auto-accept-camera-and-microphone-capture";

/// Adaptateur Tauri de la bulle : ouvre et ferme sa fenêtre.
#[derive(Clone)]
pub struct BubbleWindow {
    app: AppHandle,
}

impl BubbleWindow {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    /// Crée la fenêtre cachée, l'arrondit, la pose en bas à droite de l'écran du curseur, puis la
    /// montre. À appeler hors du fil principal (créer une WebView2 y bloque).
    pub fn open(&self) -> Result<(), String> {
        let monitor = self.monitor_under_cursor()?;
        let area = monitor.work_area();
        let (x, y) = default_position(
            WorkArea {
                left: area.position.x,
                top: area.position.y,
                width: area.size.width,
                height: area.size.height,
            },
            DEFAULT_DIAMETER,
        );
        let window = self.build_hidden()?;
        if let Err(reason) = shape_and_place(&window, PhysicalPosition::new(x, y)) {
            let _ = window.destroy();
            return Err(reason);
        }
        // Montrée tout de suite : la page charge sur un fond sombre, puis l'image arrive.
        window
            .show()
            .map_err(|error| format!("affichage de la bulle caméra : {error}"))
    }

    /// Détruit la fenêtre : WebView2 relâche la webcam, le voyant s'éteint.
    pub fn close(&self) {
        if let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) {
            let _ = window.destroy();
        }
    }

    fn build_hidden(&self) -> Result<WebviewWindow, String> {
        let data_directory = self
            .app
            .path()
            .app_local_data_dir()
            .map_err(|error| format!("dossier de données de la bulle caméra : {error}"))?
            .join(DATA_FOLDER);
        WebviewWindowBuilder::new(
            &self.app,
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

    /// L'écran qui porte le curseur, sinon l'écran principal.
    fn monitor_under_cursor(&self) -> Result<Monitor, String> {
        let under_cursor = self
            .app
            .cursor_position()
            .ok()
            .and_then(|point| self.app.monitor_from_point(point.x, point.y).ok().flatten());
        under_cursor
            .or_else(|| self.app.primary_monitor().ok().flatten())
            .ok_or_else(|| "aucun écran trouvé pour la bulle caméra".to_string())
    }
}

/// Taille en pixels physiques, place, puis découpe ronde. Position avant et après la taille : un
/// écran d'une autre échelle peut la changer.
fn shape_and_place(window: &WebviewWindow, position: PhysicalPosition<i32>) -> Result<(), String> {
    let side = DEFAULT_DIAMETER;
    window
        .set_position(position)
        .and_then(|()| window.set_size(PhysicalSize::new(side, side)))
        .and_then(|()| window.set_position(position))
        .map_err(|error| format!("placement de la bulle caméra : {error}"))?;
    make_round(window, side as i32)
}

/// Découpe la fenêtre en disque (`SetWindowRgn`), comme le projecteur : tout ce qui est hors du
/// disque laisse passer la souris et ne s'affiche pas.
fn make_round(window: &WebviewWindow, diameter: i32) -> Result<(), String> {
    let handle = window
        .hwnd()
        .map_err(|error| format!("poignée de la bulle caméra : {error}"))?;
    let hwnd = HWND(handle.0);
    // SAFETY : région créée ici ; en cas de succès Windows en devient propriétaire, sinon on la libère.
    unsafe {
        let region = CreateEllipticRgn(0, 0, diameter, diameter);
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(HGDIOBJ(region.0));
            return Err("découpe ronde de la bulle caméra refusée par Windows".to_string());
        }
    }
    Ok(())
}
