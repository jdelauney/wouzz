// Le cadre de la fenêtre de la bulle caméra : sa taille, sa place et sa découpe. Avec l'ombre, la fenêtre
// est plus grande que la bulle d'une marge de chaque côté (l'ombre est dessinée par la page dans cette
// marge) ; la « place » de la bulle (coin haut gauche, hauteur) reste celle de la bulle seule, c'est elle
// qui est gardée dans `settings.json` et lue par la capture. Ce fichier fait la conversion.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_corner::BubbleCorner;
use crate::features::camera::domain::bubble_fullscreen::BubbleFullscreen;
use crate::features::camera::domain::bubble_placement::{BubblePlace, WorkArea, keep_inside};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_look::current_look;
use crate::features::camera::infrastructure::bubble_region::{clear_shape, make_shape};
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;

/// Le cadre de la bulle ouverte. Il garde la marge que sa fenêtre a vraiment en ce moment (0 sans ombre) :
/// c'est l'état de la fenêtre, lu par la place gardée, le glisser et le changement d'échelle d'écran. Les
/// copies (minuteur de retour dans l'écran, écouteur d'événements) partagent cette marge.
#[derive(Clone)]
pub(super) struct BubbleFrame {
    app: AppHandle,
    /// Marge d'ombre de la fenêtre ouverte, en pixels physiques.
    margin: Arc<AtomicI32>,
    /// Plein écran ou non, et la place d'avant : partagé comme la marge, jamais écrit dans les réglages.
    fullscreen: Arc<Mutex<BubbleFullscreen>>,
    /// Un raccourci de coin ou du plein écran à la fois : tenu sur toute sa mise en place.
    shortcuts: Arc<Mutex<()>>,
}

impl BubbleFrame {
    pub(super) fn new(app: AppHandle) -> Self {
        Self {
            app,
            margin: Arc::new(AtomicI32::new(0)),
            fullscreen: Arc::new(Mutex::new(BubbleFullscreen::default())),
            shortcuts: Arc::new(Mutex::new(())),
        }
    }

    /// La marge que la fenêtre ouverte a en ce moment, en pixels physiques.
    pub(super) fn margin(&self) -> i32 {
        self.margin.load(Ordering::SeqCst)
    }

    fn fullscreen_state(&self) -> MutexGuard<'_, BubbleFullscreen> {
        self.fullscreen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Le tour d'un raccourci de coin ou du plein écran : jamais pris par le fil principal ni la procédure de fenêtre.
    fn shortcut_turn(&self) -> MutexGuard<'_, ()> {
        self.shortcuts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// La bulle est-elle en plein écran ? Alors ni glisser, ni molette, ni écriture de la place.
    pub(super) fn is_fullscreen(&self) -> bool {
        self.fullscreen_state().is_active()
    }

    /// La place à écrire dans les réglages : `None` en plein écran, jamais gardé.
    pub(super) fn place_to_keep(&self, current: BubblePlace) -> Option<BubblePlace> {
        self.fullscreen_state().place_to_keep(current)
    }

    /// La fenêtre est détruite ou rouverte : plus de plein écran (la place gardée est celle d'avant).
    pub(super) fn forget_fullscreen(&self) {
        self.fullscreen_state().leave();
    }

    /// Taille en pixels physiques (bulle plus marges), place, puis découpe. Position avant et après la
    /// taille : un écran d'une autre échelle peut la changer.
    pub(super) fn shape_and_place(
        &self,
        window: &WebviewWindow,
        place: BubblePlace,
        shape: BubbleShape,
        margin: i32,
    ) -> Result<(), String> {
        let position = PhysicalPosition::new(place.x - margin, place.y - margin);
        let width = shape.width_for(place.diameter) as i32 + 2 * margin;
        let height = place.diameter as i32 + 2 * margin;
        let size = PhysicalSize::new(width as u32, height as u32);
        window
            .set_position(position)
            .and_then(|()| window.set_size(size))
            .and_then(|()| window.set_position(position))
            .map_err(|error| format!("placement de la bulle caméra : {error}"))?;
        self.margin.store(margin, Ordering::SeqCst);
        make_shape(window, (width, height), margin, shape)
    }

    /// Où est la bulle maintenant (la fenêtre n'a pas de bordure : dehors = dedans, marge d'ombre en moins).
    pub(super) fn read_place(&self, window: &WebviewWindow) -> Option<BubblePlace> {
        let margin = self.margin();
        let position = window.outer_position().ok()?;
        let size = window.outer_size().ok()?;
        Some(BubblePlace {
            x: position.x + margin,
            y: position.y + margin,
            diameter: size.height.saturating_sub(2 * margin as u32),
        })
    }

    /// La largeur de la bulle seule, sans les marges, d'une fenêtre large de `window_width`.
    pub(super) fn bubble_width(&self, window_width: u32) -> u32 {
        window_width.saturating_sub(2 * self.margin() as u32)
    }

    /// La place ramenée dans l'écran qui porte son centre, avec `margin` pixels libres autour (l'ombre).
    /// Un centre hors de tout écran (bulle lâchée loin) ramène la bulle sur l'écran principal.
    pub(super) fn fitted(
        &self,
        place: BubblePlace,
        shape: BubbleShape,
        margin: i32,
    ) -> BubblePlace {
        self.monitor_of(place, shape).map_or(place, |monitor| {
            keep_inside(place, shape, screen_area_of(&monitor), margin)
        })
    }

    /// L'écran qui porte le centre de la bulle, sinon l'écran principal.
    fn monitor_of(&self, place: BubblePlace, shape: BubbleShape) -> Option<Monitor> {
        let center_x = f64::from(place.x) + f64::from(shape.width_for(place.diameter)) / 2.0;
        let center_y = f64::from(place.y) + f64::from(place.diameter) / 2.0;
        self.monitor_at(center_x, center_y)
    }

    /// L'écran qui porte ce point du bureau, sinon l'écran principal.
    fn monitor_at(&self, x: f64, y: f64) -> Option<Monitor> {
        match self.app.monitor_from_point(x, y) {
            Ok(Some(monitor)) => Some(monitor),
            _ => self.app.primary_monitor().ok().flatten(),
        }
    }

    /// Envoie la bulle ouverte dans ce coin de la zone de travail de son écran (hors barre des tâches),
    /// ombre comprise ; même taille, même forme. Rend la nouvelle place, et si la bulle sortait du plein
    /// écran (que l'appelant doit dire à la page). Sans bulle ouverte, ne fait rien.
    pub(super) fn move_to_corner(
        &self,
        corner: BubbleCorner,
        spot: &BubbleSpot,
    ) -> Result<Option<(BubblePlace, bool)>, String> {
        let _turn = self.shortcut_turn();
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(None);
        };
        let place = self
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        let look = current_look(&self.app);
        let (shape, margin) = (look.shape, look.shadow_margin);
        let monitor = self
            .monitor_of_window(&window)
            .ok_or("aucun écran trouvé pour la bulle caméra")?;
        // Depuis le plein écran, la bulle retrouve la taille qu'elle avait avant.
        let diameter = self.fullscreen_state().diameter_back(place.diameter);
        let next = corner.place(shape, diameter, work_area_of(&monitor), margin);
        self.shape_and_place(&window, next, shape, margin)?;
        // Le plein écran n'est quitté qu'une fois la place posée : un minuteur ne garde jamais le plein écran.
        let was_fullscreen = self.fullscreen_state().leave().is_some();
        spot.set(Some(next), shape.width_for(next.diameter));
        Ok(Some((next, was_fullscreen)))
    }

    /// Met la bulle ouverte sur tout l'écran qui la porte (barre des tâches comprise), sans marge d'ombre ni
    /// découpe : la page montre alors la webcam recadrée, jamais étirée. Rend `false` sans rien changer si
    /// la bulle est déjà en plein écran ou fermée. La place d'avant est gardée pour le retour.
    pub(super) fn enter_fullscreen(&self, spot: &BubbleSpot) -> Result<bool, String> {
        let _turn = self.shortcut_turn();
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(false);
        };
        let place = self
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        let monitor = self
            .monitor_of_window(&window)
            .ok_or("aucun écran trouvé pour la bulle caméra")?;
        if !self.fullscreen_state().enter(place) {
            return Ok(false);
        }
        let (full, width) = BubbleFullscreen::place_on(screen_area_of(&monitor));
        if let Err(reason) = self.fill_screen(&window, full, width) {
            self.fullscreen_state().leave();
            return Err(reason);
        }
        spot.set(Some(full), width);
        Ok(true)
    }

    /// La fenêtre couvre `full` (largeur `width`), sans marge ni découpe.
    fn fill_screen(
        &self,
        window: &WebviewWindow,
        full: BubblePlace,
        width: u32,
    ) -> Result<(), String> {
        let position = PhysicalPosition::new(full.x, full.y);
        window
            .set_position(position)
            .and_then(|()| window.set_size(PhysicalSize::new(width, full.diameter)))
            .and_then(|()| window.set_position(position))
            .map_err(|error| format!("plein écran de la bulle caméra : {error}"))?;
        self.margin.store(0, Ordering::SeqCst);
        clear_shape(window)
    }

    /// L'écran qui porte le centre de la fenêtre (la bulle ou, en plein écran, l'écran entier).
    fn monitor_of_window(&self, window: &WebviewWindow) -> Option<Monitor> {
        let position = window.outer_position().ok()?;
        let size = window.outer_size().ok()?;
        self.monitor_at(
            f64::from(position.x) + f64::from(size.width) / 2.0,
            f64::from(position.y) + f64::from(size.height) / 2.0,
        )
    }

    /// Remet la bulle à sa taille voulue après un changement d'échelle d'écran, puis refait la découpe.
    /// Un seul appel par changement d'échelle : pas de boucle si Windows change encore la taille.
    pub(super) fn restore_diameter(&self, diameter: u32) {
        if self.is_fullscreen() {
            return;
        }
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return;
        };
        let shape = current_look(&self.app).shape;
        let margin = self.margin();
        let size = PhysicalSize::new(
            shape.width_for(diameter) + 2 * margin as u32,
            diameter + 2 * margin as u32,
        );
        let result = window
            .set_size(size)
            .map_err(|error| format!("taille de la bulle caméra : {error}"))
            .and_then(|()| {
                make_shape(
                    &window,
                    (size.width as i32, size.height as i32),
                    margin,
                    shape,
                )
            });
        if let Err(reason) = result {
            eprintln!("bulle caméra : {reason}");
        }
    }

    /// Après un glisser : la bulle et son ombre sont ramenées dans l'écran si elles en sortent. À appeler sur
    /// un fil à part (jamais dans la procédure de la fenêtre). Sans bulle ouverte, ne fait rien.
    pub(super) fn bring_back_inside(&self, spot: &BubbleSpot) {
        if self.is_fullscreen() {
            return;
        }
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return;
        };
        let Some(place) = self.read_place(&window) else {
            return;
        };
        let shape = current_look(&self.app).shape;
        let margin = self.margin();
        let inside = self.fitted(place, shape, margin);
        if inside == place {
            return;
        }
        match self.shape_and_place(&window, inside, shape, margin) {
            Ok(()) => spot.set(Some(inside), shape.width_for(inside.diameter)),
            Err(reason) => eprintln!("bulle caméra : {reason}"),
        }
    }
}

pub(super) fn work_area_of(monitor: &Monitor) -> WorkArea {
    let area = monitor.work_area();
    WorkArea {
        left: area.position.x,
        top: area.position.y,
        width: area.size.width,
        height: area.size.height,
    }
}

pub(super) fn screen_area_of(monitor: &Monitor) -> WorkArea {
    WorkArea {
        left: monitor.position().x,
        top: monitor.position().y,
        width: monitor.size().width,
        height: monitor.size().height,
    }
}
