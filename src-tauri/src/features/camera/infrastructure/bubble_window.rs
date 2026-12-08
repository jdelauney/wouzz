// La fenêtre « camera-bubble » : le médaillon de la webcam (rond, carré ou rectangle 16:9). Son contenu est en React
// (`src/app/camera-bubble/`), qui lit la webcam par `getUserMedia` ; ce fichier la crée, l'arrondit
// et la pose.
//
// Règle du projet, à l'inverse des fenêtres de contrôle : la bulle n'est JAMAIS protégée de la
// capture (`set_content_protected` n'est pas appelé), puisque la vidéo doit la montrer. Elle ne prend
// pas le focus : le créateur continue de taper dans son application.
//
// Place et taille : le créateur la glisse (attribut `data-tauri-drag-region` de la page) et la
// redimensionne à la molette (commande `resize_camera_bubble`) ; la place est gardée dans
// `settings.json` une seule fois, quand plus rien ne bouge depuis un court instant.
//
// Webcam sans demande : WebView2 afficherait sa propre demande « utiliser la caméra » dans une bulle
// de 200 px, donc dans la vidéo. La bulle a son propre dossier de données WebView2 (obligatoire dès
// que les arguments du navigateur diffèrent de ceux des autres fenêtres) et deux arguments qui
// acceptent d'office la demande ; l'accès réel reste soumis aux paramètres de confidentialité de Windows.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_placement::{
    BubblePlace, DEFAULT_DIAMETER, WorkArea, initial_place, keep_inside, reshaped,
    resized_around_center, wheel_diameter,
};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_region::make_shape;
use crate::features::camera::infrastructure::debounced_save::DebouncedSave;
use crate::features::settings::SettingsService;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

pub const CAMERA_BUBBLE_LABEL: &str = "camera-bubble";
/// Événement reçu par la page de la bulle quand la forme ou la caméra change (charge : `BubbleLook`).
pub const EVENT_BUBBLE_LOOK: &str = "bubble-look";

/// Ce que la page de la bulle a besoin de savoir : la forme à dessiner et le nom de la caméra voulue
/// (`None` : la caméra par défaut). Les deux viennent des Réglages, jamais de la page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BubbleLook {
    pub shape: BubbleShape,
    pub camera_name: Option<String>,
}

/// La forme et la caméra courantes des Réglages (la bulle ronde et la caméra par défaut sans Réglages).
pub fn current_look(app: &AppHandle) -> BubbleLook {
    app.try_state::<SettingsService>().map_or(
        BubbleLook {
            shape: BubbleShape::default(),
            camera_name: None,
        },
        |settings| BubbleLook {
            shape: settings.appearance_state().current().camera.shape,
            camera_name: settings.camera_device(),
        },
    )
}

/// Sous-dossier des données locales de l'app réservé à la WebView2 de la bulle.
const DATA_FOLDER: &str = "camera-bubble-webview";

/// Les arguments par défaut de Tauri (écrasés dès qu'on en donne) plus l'acceptation d'office de
/// la caméra, pour que WebView2 n'affiche pas sa demande dans la bulle (elle serait dans la vidéo) :
/// `use-fake-ui-for-media-stream` (documenté par Microsoft) et `auto-accept-camera-and-microphone-capture`
/// (celui que Microsoft recommande ; il accepte aussi le micro, jamais demandé : `audio: false`).
/// Le choix entre les deux se confirmera au test sur le PC.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --use-fake-ui-for-media-stream --auto-accept-camera-and-microphone-capture";

/// Silence qui marque la fin d'un glisser ou d'une série de crans de molette.
const SAVE_DELAY: Duration = Duration::from_millis(600);

/// Adaptateur Tauri de la bulle : ouvre, redimensionne et ferme sa fenêtre, et garde sa place.
#[derive(Clone)]
pub struct BubbleWindow {
    app: AppHandle,
    /// La dernière place connue des réglages (ou posée à l'ouverture) : une écriture n'a lieu que
    /// si la bulle en est partie.
    last_saved: Arc<Mutex<Option<BubblePlace>>>,
    saver: DebouncedSave,
    /// Le diamètre voulu par le créateur (pixels physiques), rendu après un changement d'échelle d'écran.
    diameter: Arc<AtomicU32>,
    /// Où est la bulle maintenant : lu par la capture pour noter sa place dans la vidéo.
    spot: BubbleSpot,
}

impl BubbleWindow {
    pub fn new(app: AppHandle, spot: BubbleSpot) -> Self {
        let last_saved = Arc::new(Mutex::new(None));
        let saver = {
            let (app, last_saved) = (app.clone(), Arc::clone(&last_saved));
            DebouncedSave::new(SAVE_DELAY, move || save_if_moved(&app, &last_saved))
        };
        Self {
            app,
            last_saved,
            saver,
            diameter: Arc::new(AtomicU32::new(DEFAULT_DIAMETER)),
            spot,
        }
    }

    /// Crée la fenêtre cachée, l'arrondit, la pose là où le créateur l'avait laissée (sinon en bas
    /// à droite de l'écran du curseur), puis la montre. À appeler hors du fil principal (créer une
    /// WebView2 y bloque).
    pub fn open(&self) -> Result<(), String> {
        let shape = current_look(&self.app).shape;
        let place = fitted(&self.app, self.starting_place(shape)?, shape);
        let window = self.build_hidden()?;
        if let Err(reason) = shape_and_place(&window, place, shape) {
            let _ = window.destroy();
            return Err(reason);
        }
        *self
            .last_saved
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(place);
        self.diameter.store(place.diameter, Ordering::SeqCst);
        self.spot.set(Some(place), shape.width_for(place.diameter));
        self.listen(&window);
        // Montrée tout de suite : la page charge sur un fond sombre, puis l'image arrive.
        window
            .show()
            .map_err(|error| format!("affichage de la bulle caméra : {error}"))
    }

    /// Un déplacement est un geste (la place sera gardée) ; un changement d'échelle d'écran remet le
    /// diamètre voulu. Installée après la pose : ses propres déplacements ne sont pas un geste.
    fn listen(&self, window: &WebviewWindow) {
        let saver = self.saver.clone();
        let app = self.app.clone();
        let diameter = Arc::clone(&self.diameter);
        let spot = self.spot.clone();
        window.on_window_event(move |event| match event {
            WindowEvent::Moved(position) => {
                spot.move_to(position.x, position.y);
                saver.touch();
            }
            // Windows garde la taille logique, donc la physique change : fil à part, une fois par changement.
            WindowEvent::ScaleFactorChanged { .. } => {
                let wanted = diameter.load(Ordering::SeqCst);
                let app = app.clone();
                std::thread::spawn(move || restore_diameter(&app, wanted));
            }
            _ => {}
        });
    }

    /// Un cran de molette : la bulle grandit ou rétrécit autour de son centre, entre 120 et
    /// 400 px. Sans bulle ouverte, ne fait rien.
    pub fn resize(&self, grow: bool) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        let current = read_place(&window).ok_or("place de la bulle caméra illisible")?;
        let shape = current_look(&self.app).shape;
        let wanted = wheel_diameter(current.diameter, grow);
        if wanted == current.diameter {
            return Ok(());
        }
        let next = fitted(
            &self.app,
            resized_around_center(current, shape, wanted),
            shape,
        );
        shape_and_place(&window, next, shape)?;
        self.diameter.store(next.diameter, Ordering::SeqCst);
        self.spot.set(Some(next), shape.width_for(next.diameter));
        self.saver.touch();
        Ok(())
    }

    /// La forme ou la caméra a changé dans les Réglages : la fenêtre prend aussitôt sa nouvelle taille et
    /// sa découpe, autour du même centre et ramenée dans l'écran, et la page est prévenue (elle redessine
    /// ses coins et rouvre la caméra voulue). Sans bulle ouverte, ne fait rien : la bulle lira les
    /// Réglages à son ouverture. À appeler hors du fil principal.
    pub fn apply_look(&self) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        let look = current_look(&self.app);
        if let (Some(place), Ok(size)) = (read_place(&window), window.outer_size()) {
            let next = fitted(
                &self.app,
                reshaped(place, size.width, look.shape),
                look.shape,
            );
            shape_and_place(&window, next, look.shape)?;
            self.spot
                .set(Some(next), look.shape.width_for(next.diameter));
            self.saver.touch();
        }
        window
            .emit_to(CAMERA_BUBBLE_LABEL, EVENT_BUBBLE_LOOK, look)
            .map_err(|error| format!("forme de la bulle caméra : {error}"))
    }

    /// Garde la place d'un geste encore en attente, puis détruit la fenêtre : WebView2 relâche la
    /// webcam, le voyant s'éteint.
    pub fn close(&self) {
        save_if_moved(&self.app, &self.last_saved);
        self.spot.set(None, 0);
        if let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) {
            let _ = window.destroy();
        }
    }

    /// La place gardée si son centre tombe sur un écran branché, sinon la place par défaut.
    fn starting_place(&self, shape: BubbleShape) -> Result<BubblePlace, String> {
        let default_area = work_area_of(&self.monitor_under_cursor()?);
        let screens: Vec<WorkArea> = self
            .app
            .available_monitors()
            .map_err(|error| format!("liste des écrans : {error}"))?
            .iter()
            .map(screen_area_of)
            .collect();
        let saved = self
            .app
            .try_state::<SettingsService>()
            .and_then(|settings| settings.camera_bubble());
        Ok(initial_place(saved, shape, &screens, default_area))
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

/// Taille en pixels physiques (largeur selon la forme), place, puis découpe. Position avant et après
/// la taille : un écran d'une autre échelle peut la changer.
fn shape_and_place(
    window: &WebviewWindow,
    place: BubblePlace,
    shape: BubbleShape,
) -> Result<(), String> {
    let position = PhysicalPosition::new(place.x, place.y);
    let (width, height) = (shape.width_for(place.diameter), place.diameter);
    window
        .set_position(position)
        .and_then(|()| window.set_size(PhysicalSize::new(width, height)))
        .and_then(|()| window.set_position(position))
        .map_err(|error| format!("placement de la bulle caméra : {error}"))?;
    make_shape(window, (width as i32, height as i32), shape)
}

/// La place ramenée dans l'écran qui porte son centre (sans écran trouvé, inchangée).
fn fitted(app: &AppHandle, place: BubblePlace, shape: BubbleShape) -> BubblePlace {
    let center_x = f64::from(place.x) + f64::from(shape.width_for(place.diameter)) / 2.0;
    let center_y = f64::from(place.y) + f64::from(place.diameter) / 2.0;
    match app.monitor_from_point(center_x, center_y) {
        Ok(Some(monitor)) => keep_inside(place, shape, screen_area_of(&monitor), 0),
        _ => place,
    }
}

/// Remet la bulle à sa taille voulue après un changement d'échelle d'écran, puis refait la découpe.
/// Un seul appel par changement d'échelle : pas de boucle si Windows change encore la taille.
fn restore_diameter(app: &AppHandle, diameter: u32) {
    let Some(window) = app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
        return;
    };
    let shape = current_look(app).shape;
    let width = shape.width_for(diameter);
    let result = window
        .set_size(PhysicalSize::new(width, diameter))
        .map_err(|error| format!("taille de la bulle caméra : {error}"))
        .and_then(|()| make_shape(&window, (width as i32, diameter as i32), shape));
    if let Err(reason) = result {
        eprintln!("bulle caméra : {reason}");
    }
}

/// Où est la bulle maintenant (la fenêtre n'a pas de bordure : dehors = dedans).
fn read_place(window: &WebviewWindow) -> Option<BubblePlace> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    Some(BubblePlace {
        x: position.x,
        y: position.y,
        diameter: size.height,
    })
}

/// Écrit la place dans les réglages si la bulle a bougé depuis la dernière fois. Sans fenêtre
/// (déjà fermée), ne fait rien.
fn save_if_moved(app: &AppHandle, last_saved: &Mutex<Option<BubblePlace>>) {
    let Some(place) = app
        .get_webview_window(CAMERA_BUBBLE_LABEL)
        .and_then(|window| read_place(&window))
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

fn work_area_of(monitor: &Monitor) -> WorkArea {
    let area = monitor.work_area();
    WorkArea {
        left: area.position.x,
        top: area.position.y,
        width: area.size.width,
        height: area.size.height,
    }
}

fn screen_area_of(monitor: &Monitor) -> WorkArea {
    WorkArea {
        left: monitor.position().x,
        top: monitor.position().y,
        width: monitor.size().width,
        height: monitor.size().height,
    }
}
