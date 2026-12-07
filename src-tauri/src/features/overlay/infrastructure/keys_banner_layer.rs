// Le bandeau des touches à l'écran : une seule fenêtre en couches, posée en bas au centre de la zone
// utile de l'écran du curseur, à l'échelle de cet écran. Elle ne bouge ni ne se redessine tant que
// le texte reste le même (jamais de fenêtre plein écran redessinée à chaque image).
// Mêmes styles que le calque : transparente aux clics, jamais active, jamais exclue de la capture.

use std::time::Instant;

use windows::Win32::Foundation::POINT;
use windows::core::Result;

use super::banner_canvas::BannerCanvas;
use super::layered_window::LayeredWindow;
use super::screen::{STANDARD_DPI, monitor_dpi, work_area};
use crate::features::input::{KeyEvent, SharedFieldState};
use crate::features::overlay::domain::keys_banner::{
    Align, BannerMetrics, KeysBanner, ScreenArea, surface_corner,
};
use crate::features::settings::domain::appearance::KeysAppearance;

pub struct KeysBannerLayer {
    banner: KeysBanner,
    /// Confirme que le champ est ordinaire avant de montrer un caractère tapé.
    focus: SharedFieldState,
    /// Les réglages « Affichage des touches » (position, taille du texte) ; la durée est dans `banner`.
    appearance: KeysAppearance,
    /// Dessin pour l'échelle de l'écran du curseur ; refait quand elle change.
    canvas: Option<BannerCanvas>,
    dpi: u32,
    /// Texte actuellement dessiné dans la surface, pour ne redessiner que s'il change.
    drawn_text: Option<String>,
    /// Coin haut gauche où la fenêtre a été posée en dernier.
    placed_at: Option<(i32, i32)>,
    is_shown: bool,
    // La fenêtre est déclarée en dernier : elle est détruite après le dessin qu'elle affiche.
    window: LayeredWindow,
}

impl KeysBannerLayer {
    /// Crée la fenêtre du bandeau (masquée). La classe de fenêtre du calque doit déjà exister.
    pub fn create(focus: SharedFieldState) -> Result<Self> {
        Ok(Self {
            banner: KeysBanner::default(),
            focus,
            appearance: KeysAppearance::tutorial(),
            canvas: None,
            dpi: STANDARD_DPI,
            drawn_text: None,
            placed_at: None,
            is_shown: false,
            window: LayeredWindow::create_additional(1)?,
        })
    }

    /// Ajoute le raccourci reçu à la suite de ceux en cours (ou fait monter son compteur) ;
    /// une modification du texte tapé attend, elle, la confirmation du champ.
    pub fn show(&mut self, event: KeyEvent) {
        match event {
            KeyEvent::Shortcut { text, at } => self.banner.show(text, at),
            KeyEvent::Typing { edit, stamp, at } => self.banner.show_typing(edit, stamp, at),
        }
    }

    /// Applique les réglages. Une autre position ou taille de texte refait la surface et le dessin à
    /// l'image suivante ; une autre durée vaut pour les prochains raccourcis.
    pub fn apply(&mut self, appearance: KeysAppearance) {
        self.banner.apply(&appearance);
        let is_layout_changed = appearance.position != self.appearance.position
            || appearance.text_size != self.appearance.text_size;
        self.appearance = appearance;
        if is_layout_changed {
            self.canvas = None;
            self.drawn_text = None;
            self.placed_at = None;
        }
    }

    /// Efface le bandeau tout de suite (effets coupés).
    pub fn clear(&mut self) {
        self.banner.clear();
        self.hide();
    }

    /// Remet le bandeau au premier plan, avec le reste du calque, sans l'activer.
    pub fn raise(&self) {
        if self.is_shown {
            self.window.raise();
        }
    }

    /// À chaque image : masque le bandeau quand son temps est écoulé, sinon le dessine et le pose
    /// sur l'écran du curseur.
    pub fn draw_frame(&mut self, now: Instant, cursor: POINT) {
        self.banner.confirm_typing(now, &self.focus);
        let Some(text) = self.banner.text_at(now) else {
            self.hide();
            return;
        };
        if !self.use_screen_scale(monitor_dpi(cursor)) {
            return;
        }
        let redrawn = self.redraw_if_text_changed(&text);
        self.place(cursor, redrawn);
    }

    /// Prépare le dessin à l'échelle `dpi` ; `false` si la surface n'a pas pu être créée
    /// (l'image est sautée, la suivante réessaie).
    fn use_screen_scale(&mut self, dpi: u32) -> bool {
        if self.canvas.is_some() && self.dpi == dpi {
            return true;
        }
        let metrics = BannerMetrics::for_text_size(self.appearance.text_size)
            .scaled(dpi as f32 / STANDARD_DPI as f32);
        let align = Align::of(self.appearance.position);
        let Ok(canvas) = BannerCanvas::create(metrics, align) else {
            return false;
        };
        self.canvas = Some(canvas);
        self.dpi = dpi;
        self.drawn_text = None;
        self.placed_at = None;
        true
    }

    /// Redessine si le texte a changé ; `true` si l'image a été refaite.
    fn redraw_if_text_changed(&mut self, text: &str) -> bool {
        let Some(canvas) = self.canvas.as_ref() else {
            return false;
        };
        if self.drawn_text.as_deref() == Some(text) || canvas.draw(text).is_err() {
            return false;
        }
        self.drawn_text = Some(text.to_owned());
        true
    }

    /// Pose la fenêtre en bas au centre de la zone utile de l'écran du curseur, puis l'affiche.
    /// Rien à faire si l'image et la place n'ont pas changé.
    fn place(&mut self, cursor: POINT, redrawn: bool) {
        let (Some(canvas), Some(area), Some(_)) =
            (self.canvas.as_ref(), work_area(cursor), &self.drawn_text)
        else {
            return;
        };
        let size = canvas.size();
        let area = ScreenArea {
            left: area.left,
            top: area.top,
            right: area.right,
            bottom: area.bottom,
        };
        let margin = canvas.metrics().bottom_margin as i32;
        let (left, top) =
            surface_corner(self.appearance.position, area, (size.cx, size.cy), margin);
        if !redrawn && self.is_shown && self.placed_at == Some((left, top)) {
            return;
        }
        let position = POINT { x: left, y: top };
        if self
            .window
            .present_rect(canvas.device_context(), position, size)
            .is_err()
        {
            return;
        }
        self.placed_at = Some((left, top));
        if !self.is_shown {
            self.window.show();
            self.is_shown = true;
        }
    }

    fn hide(&mut self) {
        if self.is_shown {
            self.window.hide();
            self.is_shown = false;
        }
    }
}
