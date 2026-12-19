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

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_corner::BubbleCorner;
use crate::features::camera::domain::bubble_placement::{BubblePlace, WorkArea, initial_place};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_builder::build_hidden;
use crate::features::camera::infrastructure::bubble_frame::{
    BubbleFrame, screen_area_of, work_area_of,
};
use crate::features::camera::infrastructure::bubble_look::{BubbleLook, current_look};
use crate::features::camera::infrastructure::bubble_save::save_if_moved;
use crate::features::camera::infrastructure::bubble_size::{ClosedSizeKeeper, SizeNotice};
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
    pub(super) app: AppHandle,
    /// Le cadre de la bulle ouverte : sa place, sa taille et la marge de son ombre.
    pub(super) frame: BubbleFrame,
    /// La dernière place connue des réglages (ou posée à l'ouverture) : une écriture n'a lieu que
    /// si la bulle en est partie.
    last_saved: Arc<Mutex<Option<BubblePlace>>>,
    pub(super) saver: Debouncer,
    /// Ramène la bulle et son ombre dans l'écran quand le glisser marque une pause.
    keeper: Debouncer,
    /// La taille réelle de la bulle ouverte (pixels physiques), ramenée à l'écran si besoin ; après un changement
    /// d'échelle d'écran, c'est elle que l'on rétablit. Tout changement de taille y passe, et la jauge des Réglages en est prévenue.
    pub(super) size_notice: SizeNotice,
    /// La taille voulue bulle fermée, en attente d'être écrite dans `settings.json`.
    pub(super) closed_size: ClosedSizeKeeper,
    /// Où est la bulle maintenant : lu par la capture pour noter sa place dans la vidéo.
    pub(super) spot: BubbleSpot,
    /// « Coller au bord » tel que la bulle l'a connu en dernier : un changement dans les Réglages se reconnaît
    /// en le comparant à ce qu'ils disent maintenant.
    stuck: Arc<AtomicBool>,
}

impl BubbleWindow {
    pub fn new(app: AppHandle, spot: BubbleSpot) -> Self {
        let frame = BubbleFrame::new(app.clone());
        let size_notice = SizeNotice::new(app.clone());
        let keeper = {
            let (frame, spot, size_notice) = (frame.clone(), spot.clone(), size_notice.clone());
            Debouncer::new(KEEP_INSIDE_DELAY, move || {
                // Ramenée dans l'écran, la bulle peut avoir rétréci : la jauge le suit.
                if let Some(place) = frame.bring_back_inside(&spot) {
                    size_notice.note(place.diameter);
                }
            })
        };
        let last_saved = Arc::new(Mutex::new(None));
        let saver = {
            let (app, frame, last_saved) = (app.clone(), frame.clone(), Arc::clone(&last_saved));
            Debouncer::new(SAVE_DELAY, move || {
                save_if_moved(&app, &frame, &last_saved);
            })
        };
        Self {
            closed_size: ClosedSizeKeeper::new(app.clone(), SAVE_DELAY),
            app,
            frame,
            last_saved,
            saver,
            keeper,
            size_notice,
            spot,
            stuck: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Crée la fenêtre cachée, l'arrondit, la pose là où le créateur l'avait laissée (sinon en bas
    /// à droite de l'écran du curseur), puis la montre. À appeler hors du fil principal (créer une
    /// WebView2 y bloque).
    pub fn open(&self) -> Result<(), String> {
        self.frame.forget_window();
        // Une taille choisie bulle fermée et pas encore écrite : elle doit être dans les réglages avant la lecture.
        self.closed_size.flush();
        let look = current_look(&self.app);
        let (outline, shape) = (look.outline(), look.shape);
        self.stuck.store(look.stick_to_edge, Ordering::SeqCst);
        let wanted = self.starting_place(shape)?;
        let place = self.frame.fitted(wanted, shape, look.keep_margin());
        let window = build_hidden(&self.app)?;
        if let Err(reason) = self.frame.shape_and_place(&window, place, outline) {
            let _ = window.destroy();
            return Err(reason);
        }
        *self
            .last_saved
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(place);
        self.size_notice.store(place.diameter);
        // Ouverte plus petite que la taille gardée (écran plus petit) : la jauge montre la taille réelle.
        if place.diameter != wanted.diameter {
            self.size_notice.emit(place.diameter);
        }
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
        let size_notice = self.size_notice.clone();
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
                let wanted = size_notice.current();
                let frame = frame.clone();
                std::thread::spawn(move || frame.restore_diameter(wanted));
            }
            _ => {}
        });
    }

    /// Un raccourci de coin : la bulle va dans ce coin de la zone de travail de son écran, ombre comprise, et
    /// sa place est gardée comme après un glisser. Sans bulle ouverte, ne fait rien. Hors du fil principal.
    /// Depuis le plein écran, la bulle retrouve la taille d'avant et la page est prévenue.
    pub fn place_in_corner(&self, corner: BubbleCorner) -> Result<(), String> {
        if let Some((place, was_fullscreen)) = self.frame.move_to_corner(corner, &self.spot)? {
            self.saver.touch();
            self.size_notice.note(place.diameter);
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
            self.size_notice.note(next.diameter);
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
        // Une taille de jauge pas encore écrite : le minuteur de `closed_size` meurt avec le processus.
        self.closed_size.flush();
        self.spot.set(None, 0);
        if let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) {
            let _ = window.destroy();
        }
        self.frame.forget_window();
    }

    /// La place gardée si son centre tombe sur un écran branché, sinon la place par défaut.
    pub(super) fn starting_place(&self, shape: BubbleShape) -> Result<BubblePlace, String> {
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
