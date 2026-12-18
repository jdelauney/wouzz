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

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_corner::BubbleCorner;
use crate::features::camera::domain::bubble_placement::{
    BubblePlace, DEFAULT_DIAMETER, WorkArea, clamp_diameter, initial_place, resized_around_center,
    wheel_diameter,
};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_builder::build_hidden;
use crate::features::camera::infrastructure::bubble_frame::{
    BubbleFrame, screen_area_of, work_area_of,
};
use crate::features::camera::infrastructure::bubble_look::{BubbleLook, current_look};
use crate::features::camera::infrastructure::bubble_save::save_if_moved;
use crate::features::camera::infrastructure::debouncer::Debouncer;
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::settings_window::SETTINGS_LABEL;
use crate::features::zoom::domain::visible_area::ZoomView;
use tauri::{AppHandle, Emitter, Manager, Monitor, WebviewWindow, WindowEvent};

pub const CAMERA_BUBBLE_LABEL: &str = "camera-bubble";
/// Événement reçu par la page de la bulle quand la forme ou la caméra change (charge : `BubbleLook`).
pub const EVENT_BUBBLE_LOOK: &str = "bubble-look";
/// Événement reçu par les Réglages après chaque changement de taille de la bulle (charge : la taille réelle, en px).
pub const EVENT_BUBBLE_SIZE: &str = "bubble-size";

/// Silence qui marque la fin d'un glisser ou d'une série de crans de molette.
const SAVE_DELAY: Duration = Duration::from_millis(600);

/// Silence qui suffit à ramener la bulle dans l'écran après un glisser (court : elle ne reste pas dehors).
const KEEP_INSIDE_DELAY: Duration = Duration::from_millis(80);

/// Adaptateur Tauri de la bulle : ouvre, redimensionne et ferme sa fenêtre, et garde sa place.
#[derive(Clone)]
pub struct BubbleWindow {
    app: AppHandle,
    /// Le cadre de la bulle ouverte : sa place, sa taille et la marge de son ombre.
    frame: BubbleFrame,
    /// La dernière place connue des réglages (ou posée à l'ouverture) : une écriture n'a lieu que
    /// si la bulle en est partie.
    last_saved: Arc<Mutex<Option<BubblePlace>>>,
    saver: Debouncer,
    /// Ramène la bulle et son ombre dans l'écran quand le glisser marque une pause.
    keeper: Debouncer,
    /// Le diamètre voulu par le créateur (pixels physiques), rendu après un changement d'échelle d'écran.
    diameter: Arc<AtomicU32>,
    /// Où est la bulle maintenant : lu par la capture pour noter sa place dans la vidéo.
    spot: BubbleSpot,
    /// « Coller au bord » tel que la bulle l'a connu en dernier : un changement dans les Réglages se reconnaît
    /// en le comparant à ce qu'ils disent maintenant.
    stuck: Arc<AtomicBool>,
}

impl BubbleWindow {
    pub fn new(app: AppHandle, spot: BubbleSpot) -> Self {
        let frame = BubbleFrame::new(app.clone());
        let keeper = {
            let (frame, spot) = (frame.clone(), spot.clone());
            Debouncer::new(KEEP_INSIDE_DELAY, move || frame.bring_back_inside(&spot))
        };
        let last_saved = Arc::new(Mutex::new(None));
        let saver = {
            let (app, frame, last_saved) = (app.clone(), frame.clone(), Arc::clone(&last_saved));
            Debouncer::new(SAVE_DELAY, move || {
                save_if_moved(&app, &frame, &last_saved);
            })
        };
        Self {
            app,
            frame,
            last_saved,
            saver,
            keeper,
            diameter: Arc::new(AtomicU32::new(DEFAULT_DIAMETER)),
            spot,
            stuck: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Crée la fenêtre cachée, l'arrondit, la pose là où le créateur l'avait laissée (sinon en bas
    /// à droite de l'écran du curseur), puis la montre. À appeler hors du fil principal (créer une
    /// WebView2 y bloque).
    pub fn open(&self) -> Result<(), String> {
        self.frame.forget_window();
        let look = current_look(&self.app);
        let (outline, shape) = (look.outline(), look.shape);
        self.stuck.store(look.stick_to_edge, Ordering::SeqCst);
        let place = self
            .frame
            .fitted(self.starting_place(shape)?, shape, look.keep_margin());
        let window = build_hidden(&self.app)?;
        if let Err(reason) = self.frame.shape_and_place(&window, place, outline) {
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
        // Montrée tout de suite : la page reste transparente jusqu'à la forme reçue, puis l'image arrive.
        window
            .show()
            .map_err(|error| format!("affichage de la bulle caméra : {error}"))
    }

    /// Un déplacement est un geste (la place sera gardée) ; un changement d'échelle d'écran remet le
    /// diamètre voulu. Installée après la pose : ses propres déplacements ne sont pas un geste.
    fn listen(&self, window: &WebviewWindow) {
        let saver = self.saver.clone();
        let keeper = self.keeper.clone();
        let frame = self.frame.clone();
        let diameter = Arc::clone(&self.diameter);
        let spot = self.spot.clone();
        window.on_window_event(move |event| match event {
            WindowEvent::Moved(position) => {
                // Réduite par le zoom en direct : ce déplacement est le nôtre, pas un glisser.
                if frame.is_zoom_engaged() {
                    return;
                }
                let margin = frame.margin();
                spot.move_to(position.x + margin, position.y + margin);
                saver.touch();
                keeper.touch();
            }
            // Windows garde la taille logique, donc la physique change : fil à part, une fois par changement.
            WindowEvent::ScaleFactorChanged { .. } => {
                let wanted = diameter.load(Ordering::SeqCst);
                let frame = frame.clone();
                std::thread::spawn(move || frame.restore_diameter(wanted));
            }
            _ => {}
        });
    }

    /// Un cran de molette : la bulle grandit ou rétrécit autour de son centre, entre 120 et
    /// 800 px (ramenée à la plus grande taille qui tient dans l'écran). Sans bulle ouverte, ne fait rien.
    pub fn resize(&self, grow: bool) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        // Plein écran : la molette n'y fait rien.
        if self.frame.is_fullscreen() {
            return Ok(());
        }
        let current = self
            .frame
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        self.resize_open(&window, current, wheel_diameter(current.diameter, grow))
            .map(|_| ())
    }

    /// La taille de la bulle, en px : celle de la bulle ouverte, sinon la taille gardée (200 px si jamais
    /// gardée). Lue par la jauge des Réglages.
    pub fn size(&self) -> u32 {
        if self.app.get_webview_window(CAMERA_BUBBLE_LABEL).is_some() {
            return self.diameter.load(Ordering::SeqCst);
        }
        self.app
            .try_state::<SettingsService>()
            .and_then(|settings| settings.camera_bubble())
            .map_or(DEFAULT_DIAMETER, |place| clamp_diameter(place.diameter))
    }

    /// La jauge des Réglages : la bulle prend cette taille (bornée à 120-800 px, puis ramenée à l'écran)
    /// autour de son centre, et la taille réelle est rendue. Bulle fermée, la taille gardée change et la
    /// bulle s'ouvrira à cette taille. Plein écran : rien ne change. Hors du fil principal.
    pub fn set_size(&self, diameter: u32) -> Result<u32, String> {
        let wanted = clamp_diameter(diameter);
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return self.keep_size(wanted);
        };
        if self.frame.is_fullscreen() {
            return Ok(self.diameter.load(Ordering::SeqCst));
        }
        let current = self
            .frame
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        self.resize_open(&window, current, wanted)
    }

    /// Redimensionne la bulle ouverte autour de son centre, ramenée dans l'écran ; garde la place, prévient
    /// les Réglages et rend la taille réelle.
    fn resize_open(
        &self,
        window: &WebviewWindow,
        current: BubblePlace,
        wanted: u32,
    ) -> Result<u32, String> {
        if wanted == current.diameter {
            return Ok(current.diameter);
        }
        let look = current_look(&self.app);
        let (outline, shape) = (look.outline(), look.shape);
        let next = self.frame.fitted(
            resized_around_center(current, shape, wanted),
            shape,
            look.keep_margin(),
        );
        self.frame.shape_and_place(window, next, outline)?;
        self.diameter.store(next.diameter, Ordering::SeqCst);
        self.spot.set(Some(next), shape.width_for(next.diameter));
        self.saver.touch();
        self.emit_size(next.diameter);
        Ok(next.diameter)
    }

    /// Bulle fermée : la taille voulue est gardée avec la place d'ouverture (celle gardée, sinon celle par défaut).
    fn keep_size(&self, wanted: u32) -> Result<u32, String> {
        let shape = current_look(&self.app).outline().shape;
        let place = BubblePlace {
            diameter: wanted,
            ..self.starting_place(shape)?
        };
        let settings = self
            .app
            .try_state::<SettingsService>()
            .ok_or("réglages indisponibles")?;
        settings
            .save_camera_bubble(place)
            .map_err(|error| format!("taille de la bulle caméra non gardée : {error}"))?;
        Ok(wanted)
    }

    /// Prévient la fenêtre des Réglages de la taille réelle (sans elle ouverte, l'événement n'a pas de destinataire).
    fn emit_size(&self, diameter: u32) {
        if let Err(error) = self
            .app
            .emit_to(SETTINGS_LABEL, EVENT_BUBBLE_SIZE, diameter)
        {
            eprintln!("taille de la bulle caméra : {error}");
        }
    }

    /// Un raccourci de coin : la bulle va dans ce coin de la zone de travail de son écran, ombre comprise, et
    /// sa place est gardée comme après un glisser. Sans bulle ouverte, ne fait rien. Hors du fil principal.
    /// Depuis le plein écran, la bulle retrouve la taille d'avant et la page est prévenue.
    pub fn place_in_corner(&self, corner: BubbleCorner) -> Result<(), String> {
        if let Some((_, was_fullscreen)) = self.frame.move_to_corner(corner, &self.spot)? {
            self.saver.touch();
            if was_fullscreen {
                self.emit_look()?;
            }
        }
        Ok(())
    }

    /// Ctrl + Maj + 0 : la webcam couvre tout l'écran de la bulle, dans la vidéo aussi. Sa place d'avant est
    /// gardée d'abord (un geste encore en attente ne serait plus écrit), puis plus rien ne l'est : le plein
    /// écran n'est jamais gardé. Déjà en plein écran ou bulle fermée : rien. Hors du fil principal.
    pub fn fullscreen(&self) -> Result<(), String> {
        save_if_moved(&self.app, &self.frame, &self.last_saved);
        if self.frame.enter_fullscreen(&self.spot)? {
            self.emit_look()?;
        }
        Ok(())
    }

    /// Le zoom en direct a changé (ou s'est arrêté) : la fenêtre est réduite et déplacée pour que la loupe la
    /// ramène à sa taille et sa place normales ; la capture est prévenue. À appeler hors du fil principal.
    pub fn follow_zoom(&self, view: Option<ZoomView>) {
        self.spot.set_zoom(view);
        self.frame.follow_zoom(view);
    }

    /// La forme ou la caméra a changé dans les Réglages : la fenêtre prend aussitôt sa nouvelle taille et
    /// sa découpe, autour du même centre et ramenée dans l'écran, et la page est prévenue. Sans bulle
    /// ouverte, ne fait rien (les Réglages sont lus à l'ouverture). Hors du fil principal.
    pub fn apply_look(&self) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        let look = current_look(&self.app);
        let was_stuck = self.stuck.swap(look.stick_to_edge, Ordering::SeqCst);
        // Plein écran : la forme et l'ombre attendent le retour dans un coin.
        if self.frame.is_fullscreen() {
            return self.emit_look();
        }
        // « Coller au bord » cochée ou décochée : une bulle posée dans un coin le suit aussitôt, une autre ne bouge pas.
        let corner = (was_stuck != look.stick_to_edge)
            .then(|| self.frame.corner_of_bubble(&window, look.shape, was_stuck))
            .flatten();
        let next = match corner {
            Some(corner) => self
                .frame
                .move_to_corner(corner, &self.spot)?
                .map(|(place, _)| place),
            None => self.frame.reshape(&window, &look)?,
        };
        if let Some(next) = next {
            self.spot
                .set(Some(next), look.shape.width_for(next.diameter));
            self.saver.touch();
        }
        self.emit_look()
    }

    /// Le contour a changé : la page est prévenue, la fenêtre ne bouge pas (le contour est pris à
    /// l'intérieur de la bulle). Sans bulle ouverte, l'événement n'a pas de destinataire.
    pub fn refresh_look(&self) -> Result<(), String> {
        self.emit_look()
    }

    /// L'arrondi des coins a changé : la découpe est refaite (voir `BubbleFrame::recut`), puis la page est
    /// prévenue. Sans bulle ouverte, ne fait rien.
    pub fn refresh_corners(&self) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        self.frame
            .recut(&window, current_look(&self.app).outline())?;
        self.emit_look()
    }

    /// Envoie à la page ce qu'elle doit montrer : les Réglages, et si la webcam est en plein écran.
    fn emit_look(&self) -> Result<(), String> {
        self.app
            .emit_to(CAMERA_BUBBLE_LABEL, EVENT_BUBBLE_LOOK, self.look())
            .map_err(|error| format!("forme de la bulle caméra : {error}"))
    }

    /// Ce que la page doit montrer maintenant : les Réglages et l'état réel du plein écran.
    pub fn look(&self) -> BubbleLook {
        BubbleLook {
            is_fullscreen: self.frame.is_fullscreen(),
            ..current_look(&self.app)
        }
    }

    /// Garde la place d'un geste encore en attente, puis détruit la fenêtre : WebView2 relâche la
    /// webcam, le voyant s'éteint. Le plein écran est oublié une fois la fenêtre détruite.
    pub fn close(&self) {
        save_if_moved(&self.app, &self.frame, &self.last_saved);
        self.spot.set(None, 0);
        if let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) {
            let _ = window.destroy();
        }
        self.frame.forget_window();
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
