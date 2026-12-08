// Le cadre de la fenêtre de la bulle caméra : sa taille, sa place et sa découpe. Avec l'ombre, la fenêtre
// est plus grande que la bulle d'une marge de chaque côté (l'ombre est dessinée par la page dans cette
// marge) ; la « place » de la bulle (coin haut gauche, hauteur) reste celle de la bulle seule, c'est elle
// qui est gardée dans `settings.json` et lue par la capture. Ce fichier fait la conversion.

use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_corner::{BubbleCorner, corner_place};
use crate::features::camera::domain::bubble_placement::{BubblePlace, WorkArea, keep_inside};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_look::current_look;
use crate::features::camera::infrastructure::bubble_region::make_shape;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;

/// Le cadre de la bulle ouverte. Il garde la marge que sa fenêtre a vraiment en ce moment (0 sans ombre) :
/// c'est l'état de la fenêtre, lu par la place gardée, le glisser et le changement d'échelle d'écran. Les
/// copies (minuteur de retour dans l'écran, écouteur d'événements) partagent cette marge.
#[derive(Clone)]
pub(super) struct BubbleFrame {
    app: AppHandle,
    /// Marge d'ombre de la fenêtre ouverte, en pixels physiques.
    margin: Arc<AtomicI32>,
}

impl BubbleFrame {
    pub(super) fn new(app: AppHandle) -> Self {
        Self {
            app,
            margin: Arc::new(AtomicI32::new(0)),
        }
    }

    /// La marge que la fenêtre ouverte a en ce moment, en pixels physiques.
    pub(super) fn margin(&self) -> i32 {
        self.margin.load(Ordering::SeqCst)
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
        match self.app.monitor_from_point(center_x, center_y) {
            Ok(Some(monitor)) => Some(monitor),
            _ => self.app.primary_monitor().ok().flatten(),
        }
    }

    /// Envoie la bulle ouverte dans ce coin de la zone de travail de son écran (hors barre des tâches),
    /// ombre comprise ; même taille, même forme. Rend la nouvelle place, que l'appelant garde. Sans bulle
    /// ouverte, ne fait rien.
    pub(super) fn move_to_corner(
        &self,
        corner: BubbleCorner,
        spot: &BubbleSpot,
    ) -> Result<Option<BubblePlace>, String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(None);
        };
        let place = self
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        let look = current_look(&self.app);
        let (shape, margin) = (look.shape, look.shadow_margin);
        let monitor = self
            .monitor_of(place, shape)
            .ok_or("aucun écran trouvé pour la bulle caméra")?;
        let area = work_area_of(&monitor);
        let next = corner_place(corner, shape, place.diameter, area, margin);
        self.shape_and_place(&window, next, shape, margin)?;
        spot.set(Some(next), shape.width_for(next.diameter));
        Ok(Some(next))
    }

    /// Remet la bulle à sa taille voulue après un changement d'échelle d'écran, puis refait la découpe.
    /// Un seul appel par changement d'échelle : pas de boucle si Windows change encore la taille.
    pub(super) fn restore_diameter(&self, diameter: u32) {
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
