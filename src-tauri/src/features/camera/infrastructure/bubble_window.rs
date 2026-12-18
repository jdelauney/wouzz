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

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_corner::BubbleCorner;
use crate::features::camera::domain::bubble_placement::{
    BubblePlace, DEFAULT_DIAMETER, WorkArea, initial_place, reshaped, resized_around_center,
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
use crate::features::zoom::domain::visible_area::ZoomView;
use tauri::{AppHandle, Emitter, Manager, Monitor, WebviewWindow, WindowEvent};

pub const CAMERA_BUBBLE_LABEL: &str = "camera-bubble";
/// Événement reçu par la page de la bulle quand la forme ou la caméra change (charge : `BubbleLook`).
pub const EVENT_BUBBLE_LOOK: &str = "bubble-look";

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
        }
    }

    /// Crée la fenêtre cachée, l'arrondit, la pose là où le créateur l'avait laissée (sinon en bas
    /// à droite de l'écran du curseur), puis la montre. À appeler hors du fil principal (créer une
    /// WebView2 y bloque).
    pub fn open(&self) -> Result<(), String> {
        self.frame.forget_window();
        let look = current_look(&self.app);
        let (shape, margin) = (look.shape, look.shadow_margin);
        let place = self
            .frame
            .fitted(self.starting_place(shape)?, shape, margin);
        let window = build_hidden(&self.app)?;
        if let Err(reason) = self.frame.shape_and_place(&window, place, shape, margin) {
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
    /// 400 px. Sans bulle ouverte, ne fait rien.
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
        let look = current_look(&self.app);
        let (shape, margin) = (look.shape, look.shadow_margin);
        let wanted = wheel_diameter(current.diameter, grow);
        if wanted == current.diameter {
            return Ok(());
        }
        let next = self
            .frame
            .fitted(resized_around_center(current, shape, wanted), shape, margin);
        self.frame.shape_and_place(&window, next, shape, margin)?;
        self.diameter.store(next.diameter, Ordering::SeqCst);
        self.spot.set(Some(next), shape.width_for(next.diameter));
        self.saver.touch();
        Ok(())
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
    /// sa découpe, autour du même centre et ramenée dans l'écran, et la page est prévenue (elle redessine
    /// ses coins et rouvre la caméra voulue). Sans bulle ouverte, ne fait rien : la bulle lira les
    /// Réglages à son ouverture. À appeler hors du fil principal.
    pub fn apply_look(&self) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        let look = current_look(&self.app);
        // Plein écran : la forme et l'ombre attendent le retour dans un coin.
        if self.frame.is_fullscreen() {
            return self.emit_look();
        }
        if let (Some(place), Some(rect)) = (
            self.frame.read_place(&window),
            self.frame.window_rect(&window),
        ) {
            let next = self.frame.fitted(
                reshaped(place, self.frame.bubble_width(rect.width), look.shape),
                look.shape,
                look.shadow_margin,
            );
            self.frame
                .shape_and_place(&window, next, look.shape, look.shadow_margin)?;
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

    /// L'arrondi des coins a changé : la découpe de la fenêtre est refaite à la même taille et à la même
    /// place, puis la page est prévenue. La découpe passe par le même chemin que la forme (`shape_and_place`,
    /// qui tient le verrou du zoom) plutôt que par un `SetWindowRgn` isolé : un appel Win32 sur la fenêtre
    /// pendant que le zoom la pose peut tout figer, et le curseur envoie une valeur à chaque cran. La
    /// fenêtre n'est ni redimensionnée ni ramenée dans l'écran (la place lue est celle qui est posée).
    /// En plein écran il n'y a pas de découpe : seule la page est prévenue. Sans bulle ouverte, ne fait rien.
    pub fn refresh_corners(&self) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        if !self.frame.is_fullscreen() {
            let look = current_look(&self.app);
            if let Some(place) = self.frame.read_place(&window) {
                self.frame
                    .shape_and_place(&window, place, look.shape, look.shadow_margin)?;
            }
        }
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
