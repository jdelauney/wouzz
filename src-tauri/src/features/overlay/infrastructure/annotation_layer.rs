// Les annotations à l'écran : une fenêtre en couches par écran, redessinée seulement quand un trait
// change. Le raccourci du dessin (Ctrl + Maj + D d'origine) demande le dessin (fil des raccourcis) ; le maintien, lui, est
// relu à chaque image par l'état réel des touches, jamais par un événement : un relâchement manqué
// laisserait sinon la souris à la fenêtre. Pendant le maintien, les fenêtres prennent la souris
// (curseur crayon, aucun clic n'atteint l'application) et la position du curseur trace le trait ;
// relâché, elles redeviennent transparentes aux clics et les traits restent visibles.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{POINT, RECT};
use windows::core::Result;

use super::annotation_window::AnnotationClass;
use super::physical_input::{is_chord_down, is_pointer_pressed};
use super::screen::{all_monitor_bounds, cursor_position, monitor_bounds};
use super::screen_annotations::ScreenAnnotations;
use crate::features::overlay::AnnotationsState;
use crate::features::overlay::domain::annotation::{Annotations, Pen, ScreenArea, StrokePoint};
use crate::features::overlay::domain::annotation_shape::AnnotationShape;
use crate::features::overlay::domain::shape_link::{ShapeKeeper, ShapeLink};
use crate::features::settings::AppearanceState;

/// Délai entre deux relevés des écrans branchés (comme le projecteur).
const SCREENS_REFRESH_INTERVAL: Duration = Duration::from_millis(500);

pub struct AnnotationLayer {
    annotations: Annotations,
    state: AnnotationsState,
    /// Les réglages de couleur et d'épaisseur, relus seulement au début d'un trait.
    appearance: AppearanceState,
    pen: Pen,
    /// Version des réglages dont `pen` est tiré.
    pen_version: u64,
    screens: Vec<ScreenAnnotations>,
    last_screens_refresh: Option<Instant>,
    /// Le raccourci du dessin est maintenu : la souris dessine.
    is_holding: bool,
    /// Le bouton principal était enfoncé à l'image précédente.
    was_pointer_pressed: bool,
    /// La forme dont le crayon est montré (les touches 1 à 6 la changent pendant le maintien).
    shown_shape: AnnotationShape,
    /// La forme choisie aux touches remonte aux Réglages ; celle des Réglages vient au calque.
    shape_link: ShapeLink,
    // La classe est déclarée en dernier : elle est retirée une fois les fenêtres détruites.
    class: AnnotationClass,
}

impl AnnotationLayer {
    /// Enregistre la classe des fenêtres ; les fenêtres, une par écran, se créent au premier maintien.
    pub fn create(
        state: AnnotationsState,
        appearance: AppearanceState,
        keeper: ShapeKeeper,
    ) -> Result<Self> {
        // Le numéro d'abord, les valeurs ensuite : un changement entre les deux est relu au 1er trait.
        let pen_version = appearance.version();
        let pen = Pen::from_appearance(&appearance.current().annotations);
        Ok(Self {
            annotations: Annotations::default(),
            shape_link: ShapeLink::new(state.clone(), appearance.clone(), keeper),
            state,
            appearance,
            pen,
            pen_version,
            screens: Vec::new(),
            last_screens_refresh: None,
            is_holding: false,
            was_pointer_pressed: false,
            shown_shape: AnnotationShape::default(),
            class: AnnotationClass::register()?,
        })
    }

    /// Une image : démarre ou arrête le maintien selon l'état réel des touches, suit la souris,
    /// puis redessine si un trait a changé. Renvoie `true` quand une fenêtre vient d'apparaître
    /// (elle doit repasser sous l'anneau).
    pub fn update(&mut self, now: Instant) -> bool {
        self.shape_link.follow_appearance();
        self.follow_chord();
        self.follow_fade(now);
        self.refresh_screens(now);
        if self.is_holding {
            self.follow_shape();
            self.follow_pointer();
        }
        if !self.screens.iter().any(ScreenAnnotations::is_stale) {
            return false;
        }
        let appeared = self.sync_windows(now);
        if appeared && self.is_holding {
            self.class.show_pencil(self.shown_shape);
        }
        appeared
    }

    /// Effets coupés : rend la souris et efface tous les traits.
    pub fn release(&mut self) {
        if self.is_holding {
            self.end_hold();
        }
        self.clear_strokes();
        self.sync_windows(Instant::now());
    }

    /// Remet les fenêtres au premier plan sans les activer : après le projecteur, avant l'anneau.
    pub fn raise(&self) {
        for screen in &self.screens {
            screen.raise();
        }
    }

    /// Tous les écrans sont à remettre à jour (mode de souris, effacement, écrans changés).
    fn mark_all_stale(&mut self) {
        for screen in &mut self.screens {
            screen.mark_stale();
        }
    }

    /// Seul l'écran de ce trait est à redessiner.
    fn mark_stale(&mut self, area: ScreenArea) {
        for screen in self.screens.iter_mut().filter(|s| s.canvas.area() == area) {
            screen.mark_stale();
        }
    }

    /// Le raccourci vient d'être pressé et ses touches sont encore enfoncées : le maintien
    /// commence. Un appui trop bref pour être vu à l'image suivante ne fait rien.
    fn follow_chord(&mut self) {
        // Échap, retenu par le hook clavier : tous les traits disparaissent.
        if self.state.take_clear_request() {
            self.clear_strokes();
        }
        let was_requested = self.state.take_drawing_request();
        let shortcut = self.state.hold_shortcut();
        if self.is_holding {
            if !is_chord_down(shortcut) {
                self.end_hold();
            }
        } else if was_requested && is_chord_down(shortcut) {
            self.begin_hold();
        }
    }

    fn clear_strokes(&mut self) {
        self.mark_all_stale();
        self.annotations.clear();
        self.state.set_has_strokes(false);
    }

    /// Effacement automatique : retire les traits dont le fondu est fini et, tant qu'un fondu court,
    /// redessine à chaque image (l'image du calque suit déjà : aucune minuterie en plus, et la
    /// souris n'a pas besoin de bouger).
    fn follow_fade(&mut self, now: Instant) {
        if self.annotations.drop_faded(now) {
            self.state.set_has_strokes(self.annotations.has_strokes());
            self.mark_all_stale();
        } else if self.annotations.is_fading(now) {
            self.mark_all_stale();
        }
    }

    /// Ferme le trait en cours : le délai d'effacement réglé (« Jamais » ou 2 à 10 s) court dès
    /// maintenant. Le réglage est lu ici, une fois par trait, pas à chaque image.
    fn end_open_stroke(&mut self) {
        let clear_after = self.appearance.current().annotations.clear_after();
        self.annotations.end_stroke_at(Instant::now(), clear_after);
    }

    /// Une touche 1 à 6 a changé la forme (retenue par le hook clavier) : le crayon en montre le signe.
    fn follow_shape(&mut self) {
        let shape = self.state.shape();
        if shape != self.shown_shape {
            self.shown_shape = shape;
            self.class.show_pencil(shape);
        }
        self.shape_link.follow_keys();
    }

    fn begin_hold(&mut self) {
        self.is_holding = true;
        self.shown_shape = self.state.shape();
        self.class.select_pencil(self.shown_shape);
        // Un bouton déjà enfoncé avant le raccourci ne commence pas un trait.
        self.was_pointer_pressed = is_pointer_pressed();
        self.last_screens_refresh = None;
        self.state.set_holding(true);
        self.mark_all_stale();
    }

    /// Relâché en plein trait : le trait s'arrête là où il est.
    fn end_hold(&mut self) {
        self.end_open_stroke();
        self.is_holding = false;
        self.was_pointer_pressed = false;
        self.state.set_holding(false);
        self.state.set_has_strokes(self.annotations.has_strokes());
        self.shape_link.end_hold();
        self.mark_all_stale();
        self.class.show_arrow();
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
                    self.mark_stroke_changed();
                }
            }
            (true, false) => {
                let screen = self.annotations.open_screen();
                self.end_open_stroke();
                if let Some(screen) = screen {
                    self.mark_stale(screen);
                }
                self.state.set_has_strokes(self.annotations.has_strokes());
            }
            (false, false) => {}
        }
        self.was_pointer_pressed = is_pressed;
    }

    fn begin_stroke(&mut self, cursor: POINT, point: StrokePoint) {
        if let Some(screen) = monitor_bounds(cursor) {
            self.refresh_pen();
            self.annotations
                .begin_stroke(to_area(screen), point, self.pen, self.shown_shape);
        }
    }

    /// Reprend la couleur et l'épaisseur réglées si les Réglages ont changé (numéro lu sans verrou) :
    /// le trait qui commence les prend, ceux déjà tracés gardent les leurs.
    fn refresh_pen(&mut self) {
        let version = self.appearance.version();
        if version != self.pen_version {
            self.pen_version = version;
            self.pen = Pen::from_appearance(&self.appearance.current().annotations);
        }
    }

    /// Un point s'ajoute au trait en cours : seul son écran est à redessiner.
    fn mark_stroke_changed(&mut self) {
        if let Some(screen) = self.annotations.open_screen() {
            self.mark_stale(screen);
        }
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
        // Un trait dont l'écran a disparu ne peut plus s'afficher : on le retire, sinon Échap serait
        // retenu sans effet visible.
        if !areas.is_empty() && self.annotations.remove_off_screens(&areas) {
            self.state.set_has_strokes(self.annotations.has_strokes());
        }
        self.screens = areas
            .into_iter()
            .filter_map(|area| ScreenAnnotations::create(&self.class, area).ok())
            .collect();
    }

    /// Met à jour les fenêtres à refaire. Sans maintien ni trait, les fenêtres et leurs surfaces (de la
    /// taille de l'écran) sont libérées. Renvoie `true` si une fenêtre vient d'apparaître.
    fn sync_windows(&mut self, now: Instant) -> bool {
        if !self.is_holding && !self.annotations.has_strokes() {
            self.screens.clear();
            return false;
        }
        let mut appeared = false;
        for screen in self.screens.iter_mut().filter(|s| s.is_stale()) {
            appeared |= screen.sync(&self.annotations, self.is_holding, now);
        }
        appeared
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
