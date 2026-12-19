// Le cadre de la fenêtre de la bulle caméra : sa taille, sa place et sa découpe. Avec l'ombre, la fenêtre
// est plus grande que la bulle d'une marge de chaque côté (l'ombre est dessinée par la page dans cette
// marge) ; la « place » de la bulle (coin haut gauche, hauteur) reste celle de la bulle seule, c'est elle
// qui est gardée dans `settings.json` et lue par la capture. Ce fichier fait la conversion.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_fullscreen::BubbleFullscreen;
use crate::features::camera::domain::bubble_placement::{
    BubblePlace, WorkArea, fit_inside, keep_margin, reshaped,
};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::domain::bubble_zoom::WindowRect;
use crate::features::camera::infrastructure::bubble_look::{BubbleLook, current_look};
use crate::features::camera::infrastructure::bubble_region::{Outline, make_shape};
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;
use crate::features::camera::infrastructure::bubble_zoom::{Cut, ZoomCompensation, current_rect};
use crate::features::zoom::domain::visible_area::ZoomView;

/// Le cadre de la bulle ouverte. Il garde la marge que sa fenêtre a vraiment en ce moment (0 sans ombre) :
/// c'est l'état de la fenêtre, lu par la place gardée, le glisser et le changement d'échelle d'écran. Les
/// copies (minuteur de retour dans l'écran, écouteur d'événements) partagent cette marge. Pendant le zoom en
/// direct, la fenêtre est réduite (`bubble_zoom`) : la place lue ici reste toujours la normale.
#[derive(Clone)]
pub(super) struct BubbleFrame {
    pub(super) app: AppHandle,
    /// Marge d'ombre de la fenêtre ouverte, en pixels physiques.
    pub(super) margin: Arc<AtomicI32>,
    /// Plein écran ou non, et la place d'avant : partagé comme la marge, jamais écrit dans les réglages.
    fullscreen: Arc<Mutex<BubbleFullscreen>>,
    /// Un raccourci de coin ou du plein écran à la fois : tenu sur toute sa mise en place.
    shortcuts: Arc<Mutex<()>>,
    /// La fenêtre réduite par le zoom en direct, et son rectangle normal.
    pub(super) zoom: ZoomCompensation,
}

impl BubbleFrame {
    pub(super) fn new(app: AppHandle) -> Self {
        Self {
            app,
            margin: Arc::new(AtomicI32::new(0)),
            fullscreen: Arc::new(Mutex::new(BubbleFullscreen::default())),
            shortcuts: Arc::new(Mutex::new(())),
            zoom: ZoomCompensation::default(),
        }
    }

    /// La marge que la fenêtre ouverte a en ce moment, en pixels physiques.
    pub(super) fn margin(&self) -> i32 {
        self.margin.load(Ordering::SeqCst)
    }

    pub(super) fn fullscreen_state(&self) -> MutexGuard<'_, BubbleFullscreen> {
        self.fullscreen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Le tour d'un raccourci de coin ou du plein écran : jamais pris par le fil principal ni la procédure de fenêtre.
    pub(super) fn shortcut_turn(&self) -> MutexGuard<'_, ()> {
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

    /// La fenêtre est détruite ou rouverte : plus de plein écran (la place gardée est celle d'avant), plus
    /// de réduction par le zoom.
    pub(super) fn forget_window(&self) {
        self.fullscreen_state().leave();
        self.zoom.reset();
    }

    /// Le zoom en direct a changé : la fenêtre ouverte est réduite et déplacée pour que la loupe la
    /// ramène à sa place normale, ou rendue à sa taille normale. À appeler sur un fil à part.
    pub(super) fn follow_zoom(&self, view: Option<ZoomView>) {
        let window = self.app.get_webview_window(CAMERA_BUBBLE_LABEL);
        if let Err(reason) = self.zoom.follow(window.as_ref(), view) {
            eprintln!("bulle caméra : {reason}");
        }
    }

    /// La fenêtre est-elle réduite par le zoom ? Alors ses déplacements sont les nôtres, jamais un glisser.
    /// Atomique : lu sur le fil principal par l'écouteur d'événements.
    pub(super) fn is_zoom_engaged(&self) -> bool {
        self.zoom.is_engaged()
    }

    /// Taille en pixels physiques (bulle plus marges), place, puis découpe. Position avant et après la
    /// taille : un écran d'une autre échelle peut la changer. Réduite si le zoom grossit l'écran.
    pub(super) fn shape_and_place(
        &self,
        window: &WebviewWindow,
        place: BubblePlace,
        outline: Outline,
    ) -> Result<(), String> {
        let Outline { shape, margin, .. } = outline;
        let rect = WindowRect {
            x: place.x - margin,
            y: place.y - margin,
            width: shape.width_for(place.diameter) + 2 * margin as u32,
            height: place.diameter + 2 * margin as u32,
        };
        let size = (rect.width as i32, rect.height as i32);
        self.zoom.place(window, rect, Cut::Shape(outline), || {
            move_window(window, rect, "placement de la bulle caméra")?;
            make_shape(window, size, outline)
        })?;
        self.margin.store(margin, Ordering::SeqCst);
        Ok(())
    }

    /// La forme a changé : la bulle garde son centre, reste dans l'écran, sa découpe suit. Rend sa place.
    pub(super) fn reshape(
        &self,
        window: &WebviewWindow,
        look: &BubbleLook,
    ) -> Result<Option<BubblePlace>, String> {
        let (Some(place), Some(rect)) = (self.read_place(window), self.window_rect(window)) else {
            return Ok(None);
        };
        let shape = look.shape;
        let wide = reshaped(place, self.bubble_width(rect.width), shape);
        let next = self.fitted(wide, shape, look.keep_margin());
        self.shape_and_place(window, next, look.outline())?;
        Ok(Some(next))
    }

    /// L'arrondi des coins a changé : la découpe est refaite à la même taille et à la même place, par
    /// `shape_and_place` (verrou du zoom tenu : un `SetWindowRgn` isolé pendant que le zoom pose la fenêtre
    /// peut tout figer, et le curseur envoie une valeur à chaque cran). Rien en plein écran (pas de découpe).
    pub(super) fn recut(&self, window: &WebviewWindow, outline: Outline) -> Result<(), String> {
        if self.is_fullscreen() {
            return Ok(());
        }
        self.read_place(window)
            .map_or(Ok(()), |place| self.shape_and_place(window, place, outline))
    }

    /// Où est la bulle maintenant (la fenêtre n'a pas de bordure : dehors = dedans, marge d'ombre en moins).
    pub(super) fn read_place(&self, window: &WebviewWindow) -> Option<BubblePlace> {
        let margin = self.margin();
        let rect = self.window_rect(window)?;
        Some(BubblePlace {
            x: rect.x + margin,
            y: rect.y + margin,
            diameter: rect.height.saturating_sub(2 * margin as u32),
        })
    }

    /// Le rectangle normal de la fenêtre : celui que le zoom a réduit, sinon celui de la fenêtre.
    pub(super) fn window_rect(&self, window: &WebviewWindow) -> Option<WindowRect> {
        self.zoom.normal_rect().or_else(|| current_rect(window))
    }

    /// La largeur de la bulle seule, sans les marges, d'une fenêtre large de `window_width`.
    pub(super) fn bubble_width(&self, window_width: u32) -> u32 {
        window_width.saturating_sub(2 * self.margin() as u32)
    }

    /// La place ramenée dans l'écran qui porte son centre, avec `margin` pixels libres autour (l'ombre) :
    /// décalée vers l'intérieur, et réduite à la plus grande taille qui tient si l'écran est trop petit.
    /// Un centre hors de tout écran (bulle lâchée loin) ramène la bulle sur l'écran principal.
    pub(super) fn fitted(
        &self,
        place: BubblePlace,
        shape: BubbleShape,
        margin: i32,
    ) -> BubblePlace {
        self.monitor_of(place, shape).map_or(place, |monitor| {
            fit_inside(place, shape, screen_area_of(&monitor), margin)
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

    /// L'écran qui porte le centre de la fenêtre (la bulle ou, en plein écran, l'écran entier).
    pub(super) fn monitor_of_window(&self, window: &WebviewWindow) -> Option<Monitor> {
        let rect = self.window_rect(window)?;
        self.monitor_at(
            f64::from(rect.x) + f64::from(rect.width) / 2.0,
            f64::from(rect.y) + f64::from(rect.height) / 2.0,
        )
    }

    /// Remet la bulle à sa taille voulue après un changement d'échelle d'écran, puis refait la découpe.
    /// Un seul appel par changement d'échelle : pas de boucle si Windows change encore la taille.
    pub(super) fn restore_diameter(&self, diameter: u32) {
        // Réduite par le zoom : la taille normale est celle que le retour du zoom rendra.
        if self.is_fullscreen() || self.is_zoom_engaged() {
            return;
        }
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return;
        };
        let outline = Outline {
            margin: self.margin(),
            ..current_look(&self.app).outline()
        };
        let (shape, margin) = (outline.shape, outline.margin);
        let size = PhysicalSize::new(
            shape.width_for(diameter) + 2 * margin as u32,
            diameter + 2 * margin as u32,
        );
        let result = window
            .set_size(size)
            .map_err(|error| format!("taille de la bulle caméra : {error}"))
            .and_then(|()| make_shape(&window, (size.width as i32, size.height as i32), outline));
        if let Err(reason) = result {
            eprintln!("bulle caméra : {reason}");
        }
    }

    /// Après un glisser : la bulle et son ombre sont ramenées dans l'écran si elles en sortent. À appeler sur
    /// un fil à part (jamais dans la procédure de la fenêtre). Sans bulle ouverte, ne fait rien. Rend la nouvelle
    /// place si la bulle a bougé (sa taille a pu rétrécir).
    pub(super) fn bring_back_inside(&self, spot: &BubbleSpot) -> Option<BubblePlace> {
        if self.is_fullscreen() {
            return None;
        }
        let window = self.app.get_webview_window(CAMERA_BUBBLE_LABEL)?;
        let place = self.read_place(&window)?;
        let look = current_look(&self.app);
        let outline = Outline {
            margin: self.margin(),
            ..look.outline()
        };
        let shape = outline.shape;
        // Collée au bord, la bulle n'est pas repoussée par la marge de son ombre : celle-ci sort de l'écran.
        let keep = keep_margin(outline.margin, look.stick_to_edge);
        let inside = self.fitted(place, shape, keep);
        if inside == place {
            return None;
        }
        if let Err(reason) = self.shape_and_place(&window, inside, outline) {
            eprintln!("bulle caméra : {reason}");
            return None;
        }
        spot.set(Some(inside), shape.width_for(inside.diameter));
        Some(inside)
    }
}

/// Pose la fenêtre à ce rectangle, position avant et après la taille (un écran d'une autre échelle peut
/// changer la position) ; `context` ouvre le message d'erreur.
pub(super) fn move_window(
    window: &WebviewWindow,
    rect: WindowRect,
    context: &str,
) -> Result<(), String> {
    let position = PhysicalPosition::new(rect.x, rect.y);
    window
        .set_position(position)
        .and_then(|()| window.set_size(PhysicalSize::new(rect.width, rect.height)))
        .and_then(|()| window.set_position(position))
        .map_err(|error| format!("{context} : {error}"))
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
