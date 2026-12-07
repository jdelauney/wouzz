// Le projecteur à l'écran : une fenêtre sombre à opacité uniforme par écran, celle de l'écran du
// curseur percée d'une région ronde (`SetWindowRgn`) qui le suit. Aucun pixel n'est redessiné :
// seuls la région et l'opacité changent, et seulement quand le curseur, l'écran ou le fondu bougent.
// Mêmes styles que le calque : transparentes aux clics, jamais actives, jamais exclues de la capture.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HINSTANCE, POINT, RECT};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, HBRUSH, HGDIOBJ};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::Result;

use super::dark_window::{DarkWindow, register_class, unregister_class};
use super::screen::{STANDARD_DPI, all_monitor_bounds, monitor_bounds, monitor_dpi};
use crate::features::overlay::domain::spotlight::{Spotlight, SpotlightFade};

/// `--graphite-950` (0x09, 0x09, 0x0b) en `COLORREF` (0x00BBGGRR) : le noir de l'écran assombri.
const DARK_COLOR: COLORREF = COLORREF(0x000b_0909);
/// Délai entre deux relevés des écrans branchés : assez court pour qu'un écran branché ou débranché
/// soit assombri (ou libéré) en un instant, assez long pour ne rien coûter à chaque image.
const SCREENS_REFRESH_INTERVAL: Duration = Duration::from_millis(500);

pub struct SpotlightLayer {
    spotlight: Spotlight,
    fade: SpotlightFade,
    cursor: Option<POINT>,
    screens: Vec<RECT>,
    last_screens_refresh: Option<Instant>,
    windows: Vec<DarkWindow>,
    instance: HINSTANCE,
    background: HBRUSH,
}

impl SpotlightLayer {
    /// Enregistre la classe des fenêtres sombres ; les fenêtres, une par écran, se créent à la demande.
    pub fn create(spotlight: Spotlight) -> Result<Self> {
        // SAFETY : appel Win32 sans pointeur à garder ; `None` désigne l'exécutable courant.
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None)? }.into();
        // SAFETY : la brosse appartient à cet objet, qui la supprime à sa destruction.
        let background = unsafe { CreateSolidBrush(DARK_COLOR) };
        if let Err(error) = register_class(instance, background) {
            // SAFETY : brosse créée juste au-dessus, jamais confiée à une classe enregistrée.
            let _ = unsafe { DeleteObject(HGDIOBJ(background.0)) };
            return Err(error);
        }
        Ok(Self {
            spotlight,
            fade: SpotlightFade::default(),
            cursor: None,
            screens: Vec::new(),
            last_screens_refresh: None,
            windows: Vec::new(),
            instance,
            background,
        })
    }

    /// Le rayon et l'assombrissement réglés : repris à la prochaine image dessinée, fondu en cours compris.
    pub fn set_spotlight(&mut self, spotlight: Spotlight) {
        self.spotlight = spotlight;
    }

    /// Avance le fondu d'une image : assombrit tous les écrans (cercle clair sur celui du curseur)
    /// quand `is_on`, les rend à la normale sinon, et masque les fenêtres une fois le fondu fini.
    /// Renvoie `true` quand une fenêtre vient d'apparaître (elle doit alors repasser sous l'anneau).
    /// Sans position de curseur, le cercle reste au dernier endroit connu.
    pub fn update(&mut self, is_on: bool, cursor: Option<POINT>, now: Instant) -> bool {
        self.fade.advance(is_on, now);
        if self.fade.is_clear() {
            self.hide_all();
            return false;
        }
        self.cursor = cursor.or(self.cursor);
        let Some(cursor) = self.cursor else {
            return false;
        };
        self.refresh_screens(now);
        self.draw(cursor)
    }

    /// Le fondu est fini et les fenêtres sont masquées : la boucle peut se mettre au repos.
    pub fn is_idle(&self) -> bool {
        self.fade.is_clear() && self.windows.iter().all(|window| !window.is_shown())
    }

    /// Remet les fenêtres au premier plan sans les activer. Elles doivent être remises AVANT l'anneau,
    /// les ondes et le bandeau : chaque remise passe au-dessus des précédentes.
    pub fn raise(&self) {
        for window in &self.windows {
            window.raise();
        }
    }

    fn hide_all(&mut self) {
        for window in &mut self.windows {
            window.hide();
        }
        // Au prochain allumage, les écrans sont relevés tout de suite.
        self.last_screens_refresh = None;
    }

    /// Relève les écrans branchés (de temps en temps) et ajuste le nombre de fenêtres sombres.
    fn refresh_screens(&mut self, now: Instant) {
        let is_due = self
            .last_screens_refresh
            .is_none_or(|last| now.duration_since(last) >= SCREENS_REFRESH_INTERVAL);
        if !is_due {
            return;
        }
        self.last_screens_refresh = Some(now);
        self.screens = all_monitor_bounds();
        while self.windows.len() < self.screens.len() {
            match DarkWindow::create(self.instance) {
                Ok(window) => self.windows.push(window),
                Err(_) => break,
            }
        }
        self.windows.truncate(self.screens.len());
    }

    /// Pose opacité et région de chaque fenêtre ; le cercle n'est percé que sur l'écran du curseur.
    fn draw(&mut self, cursor: POINT) -> bool {
        let alpha = self.spotlight.alpha_at(self.fade.progress());
        let cursor_screen = monitor_bounds(cursor);
        let scale = monitor_dpi(cursor) as f32 / STANDARD_DPI as f32;
        let mut appeared = false;
        for (window, screen) in self.windows.iter_mut().zip(&self.screens) {
            let hole = (cursor_screen == Some(*screen)).then(|| {
                self.spotlight
                    .hole_around(cursor.x - screen.left, cursor.y - screen.top, scale)
            });
            // Échec : fenêtre laissée telle quelle, l'image suivante réessaie.
            if window.place(*screen, hole).is_err() || window.set_alpha(alpha).is_err() {
                continue;
            }
            appeared |= window.show();
        }
        appeared
    }
}

impl Drop for SpotlightLayer {
    fn drop(&mut self) {
        // Les fenêtres d'abord : la classe ne peut être retirée qu'une fois elles détruites.
        self.windows.clear();
        unregister_class(self.instance);
        // SAFETY : brosse créée par ce fil, retirée ici une fois la classe libérée.
        let _ = unsafe { DeleteObject(HGDIOBJ(self.background.0)) };
    }
}
