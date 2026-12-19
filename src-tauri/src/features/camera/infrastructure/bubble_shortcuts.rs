// Les raccourcis de la bulle caméra (US-032) vus du cadre de sa fenêtre : un coin de la zone de travail, ou
// tout l'écran. Même cadre que `bubble_frame` (marge d'ombre, plein écran, zoom en direct).

use tauri::{Manager, WebviewWindow};

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_corner::BubbleCorner;
use crate::features::camera::domain::bubble_fullscreen::BubbleFullscreen;
use crate::features::camera::domain::bubble_placement::BubblePlace;
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::domain::bubble_zoom::WindowRect;
use crate::features::camera::infrastructure::bubble_frame::{
    BubbleFrame, move_window, screen_area_of, work_area_of,
};
use crate::features::camera::infrastructure::bubble_look::{BubbleLook, current_look};
use crate::features::camera::infrastructure::bubble_region::clear_shape;
use crate::features::camera::infrastructure::bubble_window::CAMERA_BUBBLE_LABEL;
use crate::features::camera::infrastructure::bubble_zoom::Cut;

use std::sync::atomic::Ordering;

impl BubbleFrame {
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
        // Taille ramenée à la zone de travail si elle ne tient pas (800 px sur un petit écran).
        let area = work_area_of(&monitor);
        let next = corner.place(shape, diameter, area, margin, look.stick_to_edge);
        self.shape_and_place(&window, next, look.outline())?;
        // Le plein écran n'est quitté qu'une fois la place posée : un minuteur ne garde jamais le plein écran.
        let was_fullscreen = self.fullscreen_state().leave().is_some();
        spot.set(Some(next), shape.width_for(next.diameter));
        Ok(Some((next, was_fullscreen)))
    }

    /// Le coin de la zone de travail où la bulle ouverte est posée (à 2 px près), selon les réglages d'avant
    /// (`was_stuck` et la marge d'ombre de sa fenêtre) ; `None` si elle est ailleurs, ou sans bulle ouverte.
    pub(super) fn corner_of_bubble(
        &self,
        window: &WebviewWindow,
        shape: BubbleShape,
        was_stuck: bool,
    ) -> Option<BubbleCorner> {
        let place = self.read_place(window)?;
        let monitor = self.monitor_of_window(window)?;
        BubbleCorner::recognise(
            place,
            shape,
            work_area_of(&monitor),
            self.margin(),
            was_stuck,
        )
    }

    /// La place de la bulle ouverte dans ce coin de la zone de travail à cette taille (ramenée si elle ne tient
    /// pas) : celle que garde une bulle de coin qui grandit ou rétrécit, collée ou non. `None` sans écran.
    pub(super) fn corner_place(
        &self,
        window: &WebviewWindow,
        corner: BubbleCorner,
        diameter: u32,
        look: &BubbleLook,
    ) -> Option<BubblePlace> {
        let monitor = self.monitor_of_window(window)?;
        let area = work_area_of(&monitor);
        Some(corner.place(
            look.shape,
            diameter,
            area,
            look.shadow_margin,
            look.stick_to_edge,
        ))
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

    /// La fenêtre couvre `full` (largeur `width`), sans marge ni découpe ; réduite si le zoom grossit l'écran.
    fn fill_screen(
        &self,
        window: &WebviewWindow,
        full: BubblePlace,
        width: u32,
    ) -> Result<(), String> {
        let rect = WindowRect {
            x: full.x,
            y: full.y,
            width,
            height: full.diameter,
        };
        self.zoom.place(window, rect, Cut::Clear, || {
            move_window(window, rect, "plein écran de la bulle caméra")?;
            clear_shape(window)
        })?;
        self.margin.store(0, Ordering::SeqCst);
        Ok(())
    }
}
