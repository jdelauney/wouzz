// Les annotations à l'écran : une fenêtre en couches par écran, redessinée seulement quand un trait
// change. Le raccourci Ctrl + Maj + D demande le dessin (fil des raccourcis) ; le maintien, lui, est
// relu à chaque image par l'état réel des touches, jamais par un événement : un relâchement manqué
// laisserait sinon la souris à la fenêtre. Pendant le maintien, les fenêtres prennent la souris
// (curseur crayon, aucun clic n'atteint l'application) et la position du curseur trace le trait ;
// relâché, elles redeviennent transparentes aux clics et les traits restent visibles.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{POINT, RECT};
use windows::core::Result;

use super::annotation_canvas::AnnotationCanvas;
use super::annotation_window::AnnotationClass;
use super::layered_window::LayeredWindow;
use super::physical_input::{is_chord_down, is_pointer_pressed};
use super::screen::{
    STANDARD_DPI, all_monitor_bounds, cursor_position, monitor_bounds, monitor_dpi,
};
use crate::features::overlay::AnnotationsState;
use crate::features::overlay::domain::annotation::{
    Annotations, ScreenArea, StrokeLook, StrokePoint,
};

/// Délai entre deux relevés des écrans branchés (comme le projecteur).
const SCREENS_REFRESH_INTERVAL: Duration = Duration::from_millis(500);

/// L'annotation d'un écran : sa fenêtre et la surface qu'elle affiche.
struct ScreenAnnotations {
    // La surface est déclarée avant la fenêtre : elle est libérée en premier.
    canvas: AnnotationCanvas,
    window: LayeredWindow,
    is_click_through: bool,
    is_shown: bool,
}

pub struct AnnotationLayer {
    annotations: Annotations,
    state: AnnotationsState,
    screens: Vec<ScreenAnnotations>,
    last_screens_refresh: Option<Instant>,
    /// Ctrl + Maj + D est maintenu : la souris dessine.
    is_holding: bool,
    /// Le bouton principal était enfoncé à l'image précédente.
    was_pointer_pressed: bool,
    /// Le dessin ou le mode de souris a changé : les fenêtres sont à remettre à jour.
    is_dirty: bool,
    // La classe est déclarée en dernier : elle est retirée une fois les fenêtres détruites.
    class: AnnotationClass,
}

impl AnnotationLayer {
    /// Enregistre la classe des fenêtres ; les fenêtres, une par écran, se créent au premier maintien.
    pub fn create(state: AnnotationsState) -> Result<Self> {
        Ok(Self {
            annotations: Annotations::default(),
            state,
            screens: Vec::new(),
            last_screens_refresh: None,
            is_holding: false,
            was_pointer_pressed: false,
            is_dirty: false,
            class: AnnotationClass::register()?,
        })
    }

    /// Une image : démarre ou arrête le maintien selon l'état réel des touches, suit la souris,
    /// puis redessine si un trait a changé. Renvoie `true` quand une fenêtre vient d'apparaître
    /// (elle doit repasser sous l'anneau).
    pub fn update(&mut self, now: Instant) -> bool {
        self.follow_chord();
        self.refresh_screens(now);
        if self.is_holding {
            self.follow_pointer();
        }
        if !self.is_dirty {
            return false;
        }
        self.is_dirty = false;
        let appeared = self.sync_windows();
        if appeared && self.is_holding {
            self.class.show_pencil();
        }
        appeared
    }

    /// Rend la souris sans toucher aux traits (effets coupés).
    pub fn release(&mut self) {
        if self.is_holding {
            self.end_hold();
        }
        self.sync_if_dirty();
    }

    /// Remet les fenêtres au premier plan sans les activer : après le projecteur, avant l'anneau.
    pub fn raise(&self) {
        for screen in self.screens.iter().filter(|screen| screen.is_shown) {
            screen.window.raise();
        }
    }

    fn sync_if_dirty(&mut self) {
        if self.is_dirty {
            self.is_dirty = false;
            self.sync_windows();
        }
    }

    /// Le raccourci vient d'être pressé et les trois touches sont encore enfoncées : le maintien
    /// commence. Un appui trop bref pour être vu à l'image suivante ne fait rien.
    fn follow_chord(&mut self) {
        let was_requested = self.state.take_drawing_request();
        if self.is_holding {
            if !is_chord_down() {
                self.end_hold();
            }
        } else if was_requested && is_chord_down() {
            self.begin_hold();
        }
    }

    fn begin_hold(&mut self) {
        self.is_holding = true;
        // Un bouton déjà enfoncé avant le raccourci ne commence pas un trait.
        self.was_pointer_pressed = is_pointer_pressed();
        self.last_screens_refresh = None;
        self.is_dirty = true;
    }

    /// Relâché en plein trait : le trait s'arrête là où il est.
    fn end_hold(&mut self) {
        self.annotations.end_stroke();
        self.is_holding = false;
        self.was_pointer_pressed = false;
        self.is_dirty = true;
        self.state.set_has_strokes(self.annotations.has_strokes());
    }

    /// Suit le bouton principal et le curseur : appui = début de trait, déplacement = point de plus,
    /// relâchement = fin du trait.
    fn follow_pointer(&mut self) {
        let is_pressed = is_pointer_pressed();
        let Some(cursor) = cursor_position() else {
            return;
        };
        let point = StrokePoint {
            x: cursor.x,
            y: cursor.y,
        };
        match (self.was_pointer_pressed, is_pressed) {
            (false, true) => self.begin_stroke(cursor, point),
            (true, true) => {
                if self.annotations.extend_stroke(point) {
                    self.mark_changed();
                }
            }
            (true, false) => {
                self.annotations.end_stroke();
                self.mark_changed();
            }
            (false, false) => {}
        }
        self.was_pointer_pressed = is_pressed;
    }

    fn begin_stroke(&mut self, cursor: POINT, point: StrokePoint) {
        if let Some(screen) = monitor_bounds(cursor) {
            self.annotations.begin_stroke(to_area(screen), point);
        }
    }

    fn mark_changed(&mut self) {
        self.is_dirty = true;
        self.state.set_has_strokes(self.annotations.has_strokes());
    }

    /// Relève les écrans branchés quand le maintien commence, puis de temps en temps tant que des
    /// fenêtres servent ; ajuste les fenêtres si la liste a changé.
    fn refresh_screens(&mut self, now: Instant) {
        if !self.is_holding && !self.annotations.has_strokes() {
            return;
        }
        let is_due = self
            .last_screens_refresh
            .is_none_or(|last| now.duration_since(last) >= SCREENS_REFRESH_INTERVAL);
        if !is_due {
            return;
        }
        self.last_screens_refresh = Some(now);
        let areas: Vec<ScreenArea> = all_monitor_bounds().into_iter().map(to_area).collect();
        let current: Vec<ScreenArea> = self.screens.iter().map(|s| s.canvas.area()).collect();
        if areas == current {
            return;
        }
        self.screens = areas
            .into_iter()
            .filter_map(|area| ScreenAnnotations::create(&self.class, area).ok())
            .collect();
        self.is_dirty = true;
    }

    /// Met chaque fenêtre à jour. Sans maintien ni trait, les fenêtres et leurs surfaces (de la
    /// taille de l'écran) sont libérées. Renvoie `true` si une fenêtre vient d'apparaître.
    fn sync_windows(&mut self) -> bool {
        if !self.is_holding && !self.annotations.has_strokes() {
            self.screens.clear();
            return false;
        }
        let mut appeared = false;
        for screen in &mut self.screens {
            appeared |= screen.sync(&self.annotations, self.is_holding);
        }
        appeared
    }
}

impl ScreenAnnotations {
    fn create(class: &AnnotationClass, area: ScreenArea) -> Result<Self> {
        Ok(Self {
            canvas: AnnotationCanvas::create(area)?,
            window: class.create_window()?,
            is_click_through: true,
            is_shown: false,
        })
    }

    /// Règle la souris de la fenêtre, redessine les traits de l'écran et l'affiche (ou la masque s'il
    /// n'y a rien). Renvoie `true` si elle vient d'apparaître. Échec de dessin : le prochain
    /// changement réessaie.
    fn sync(&mut self, annotations: &Annotations, is_holding: bool) -> bool {
        self.set_click_through(!is_holding);
        let area = self.canvas.area();
        if !is_holding && annotations.drawable_on(area).next().is_none() {
            self.hide();
            return false;
        }
        let scale = monitor_dpi(POINT {
            x: area.left,
            y: area.top,
        }) as f32
            / STANDARD_DPI as f32;
        if self
            .canvas
            .draw(annotations, &StrokeLook::scaled(scale), is_holding)
            .is_err()
        {
            return false;
        }
        let position = POINT {
            x: area.left,
            y: area.top,
        };
        let size = windows::Win32::Foundation::SIZE {
            cx: self.canvas.width(),
            cy: self.canvas.height(),
        };
        if self
            .window
            .present_rect(self.canvas.device_context(), position, size)
            .is_err()
        {
            return false;
        }
        self.show()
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

    fn hide(&mut self) {
        if self.is_shown {
            self.window.hide();
            self.is_shown = false;
        }
    }
}

fn to_area(bounds: RECT) -> ScreenArea {
    ScreenArea {
        left: bounds.left,
        top: bounds.top,
        right: bounds.right,
        bottom: bounds.bottom,
    }
}
