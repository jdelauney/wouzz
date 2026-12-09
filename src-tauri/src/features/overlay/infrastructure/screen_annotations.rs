// La fenêtre en couches d'un écran et la surface qui porte ses traits : on y règle la souris, on y
// redessine les traits clippés sur l'écran d'origine, puis on l'affiche ou la masque.

use std::time::Instant;

use windows::Win32::Foundation::{POINT, SIZE};
use windows::core::Result;

use super::annotation_canvas::AnnotationCanvas;
use super::annotation_window::AnnotationClass;
use super::layered_window::LayeredWindow;
use super::screen::{STANDARD_DPI, monitor_dpi};
use crate::features::overlay::domain::annotation::{Annotations, ScreenArea, StrokeLook};

/// L'annotation d'un écran : sa fenêtre et la surface qu'elle affiche.
pub struct ScreenAnnotations {
    // La surface est déclarée avant la fenêtre : elle est libérée en premier.
    pub canvas: AnnotationCanvas,
    window: LayeredWindow,
    is_click_through: bool,
    is_shown: bool,
    /// Un trait ou le mode de souris a changé : la fenêtre est à remettre à jour.
    is_stale: bool,
    /// Un échec a déjà été écrit au journal : pas un message par image.
    has_reported_failure: bool,
}

impl ScreenAnnotations {
    pub fn create(class: &AnnotationClass, area: ScreenArea) -> Result<Self> {
        Ok(Self {
            canvas: AnnotationCanvas::create(area)?,
            window: class.create_window()?,
            is_click_through: true,
            is_shown: false,
            is_stale: true,
            has_reported_failure: false,
        })
    }

    pub fn is_stale(&self) -> bool {
        self.is_stale
    }

    pub fn mark_stale(&mut self) {
        self.is_stale = true;
    }

    /// Règle la souris de la fenêtre, redessine les traits de l'écran et l'affiche (ou la masque s'il
    /// n'y a rien). Renvoie `true` si elle vient d'apparaître. Échec de dessin : le prochain
    /// changement réessaie.
    pub fn sync(&mut self, annotations: &Annotations, is_holding: bool, now: Instant) -> bool {
        self.is_stale = false;
        match self.redraw(annotations, is_holding, now) {
            Ok(has_appeared) => has_appeared,
            Err(error) => {
                self.report_failure(&error);
                false
            }
        }
    }

    /// Détail technique de l'échec, une seule fois : jamais de touche ni de position.
    fn report_failure(&mut self, error: &windows::core::Error) {
        if !self.has_reported_failure {
            self.has_reported_failure = true;
            eprintln!("annotations : dessin d'un écran impossible : {error}");
        }
    }

    fn redraw(
        &mut self,
        annotations: &Annotations,
        is_holding: bool,
        now: Instant,
    ) -> Result<bool> {
        self.set_click_through(!is_holding);
        let area = self.canvas.area();
        if !is_holding && annotations.visible_on(area, now).next().is_none() {
            self.hide();
            return Ok(false);
        }
        let scale = monitor_dpi(POINT {
            x: area.left,
            y: area.top,
        }) as f32
            / STANDARD_DPI as f32;
        self.canvas
            .draw(annotations, &StrokeLook::scaled(scale), is_holding, now)?;
        let position = POINT {
            x: area.left,
            y: area.top,
        };
        let size = SIZE {
            cx: self.canvas.width(),
            cy: self.canvas.height(),
        };
        self.window
            .present_rect(self.canvas.device_context(), position, size)?;
        Ok(self.show())
    }

    fn set_click_through(&mut self, is_click_through: bool) {
        if self.is_click_through != is_click_through {
            self.window.set_click_through(is_click_through);
            self.is_click_through = is_click_through;
        }
    }

    /// Affiche la fenêtre ; `true` si elle vient d'apparaître.
    fn show(&mut self) -> bool {
        if self.is_shown {
            return false;
        }
        self.window.show();
        self.is_shown = true;
        true
    }

    /// Remet la fenêtre au premier plan si elle est affichée.
    pub fn raise(&self) {
        if self.is_shown {
            self.window.raise();
        }
    }

    pub fn hide(&mut self) {
        if self.is_shown {
            self.window.hide();
            self.is_shown = false;
        }
    }
}
