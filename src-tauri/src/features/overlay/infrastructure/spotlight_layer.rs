// Le projecteur à l'écran : une fenêtre sombre à opacité uniforme par écran, celle de l'écran du
// curseur percée d'une région ronde (`SetWindowRgn`) qui le suit. Aucun pixel n'est redessiné :
// seuls la région et l'opacité changent, et seulement quand le curseur, l'écran ou le fondu bougent.
// Mêmes styles que le calque : transparentes aux clics, jamais actives, jamais exclues de la capture.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateEllipticRgn, CreateRectRgn, CreateSolidBrush, DeleteObject, HBRUSH, HGDIOBJ,
    HRGN, RGN_DIFF, SetWindowRgn,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOPMOST, LWA_ALPHA, RegisterClassExW,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetLayeredWindowAttributes,
    SetWindowPos, ShowWindow, UnregisterClassW, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use super::screen::{STANDARD_DPI, all_monitor_bounds, monitor_bounds, monitor_dpi};
use crate::features::overlay::domain::spotlight::{HoleBounds, Spotlight, advance_fade};

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzSpotlightWindow");
/// `--graphite-950` (0x09, 0x09, 0x0b) en `COLORREF` (0x00BBGGRR) : le noir de l'écran assombri.
const DARK_COLOR: COLORREF = COLORREF(0x000b_0909);
/// Délai entre deux relevés des écrans branchés : assez court pour qu'un écran branché ou débranché
/// soit assombri (ou libéré) en un instant, assez long pour ne rien coûter à chaque image.
const SCREENS_REFRESH_INTERVAL: Duration = Duration::from_millis(500);

/// Ce qui a été posé en dernier sur une fenêtre : sert à ne recalculer la région que si quelque
/// chose change. Sans cercle, la fenêtre couvre son écran entier.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Placement {
    screen: (i32, i32, i32, i32),
    hole: Option<HoleBounds>,
}

/// La fenêtre sombre d'un écran.
struct DarkWindow {
    handle: HWND,
    placed: Option<Placement>,
    alpha: Option<u8>,
    is_shown: bool,
}

pub struct SpotlightLayer {
    spotlight: Spotlight,
    /// Avancement du fondu : 0 = écran normal, 1 = écran assombri.
    progress: f32,
    last_tick: Option<Instant>,
    cursor: Option<POINT>,
    screens: Vec<RECT>,
    last_screens_refresh: Option<Instant>,
    windows: Vec<DarkWindow>,
    instance: HINSTANCE,
    background: HBRUSH,
}

/// Les fenêtres n'ont aucun message à traiter elles-mêmes : Windows peint le fond de la classe.
extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY : paramètres transmis tels que Windows les a donnés à la procédure de fenêtre.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

impl DarkWindow {
    fn create(instance: HINSTANCE) -> Result<Self> {
        let styles =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        // SAFETY : la classe est enregistrée ; les chaînes sont statiques.
        let handle = unsafe {
            CreateWindowExW(
                styles,
                WINDOW_CLASS_NAME,
                w!("Wouzz – projecteur"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            )?
        };
        Ok(Self {
            handle,
            placed: None,
            alpha: None,
            is_shown: false,
        })
    }

    /// Cale la fenêtre sur l'écran et lui donne la région « écran moins cercle ».
    fn place(&mut self, screen: RECT, hole: Option<HoleBounds>) -> Result<()> {
        let placement = Placement {
            screen: (screen.left, screen.top, screen.right, screen.bottom),
            hole,
        };
        if self.placed == Some(placement) {
            return Ok(());
        }
        let (width, height) = (screen.right - screen.left, screen.bottom - screen.top);
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        unsafe {
            SetWindowPos(
                self.handle,
                Some(HWND_TOPMOST),
                screen.left,
                screen.top,
                width,
                height,
                SWP_NOACTIVATE,
            )?;
        }
        let region = dark_region(width, height, hole);
        // SAFETY : en cas de succès Windows devient propriétaire de la région ; sinon on la libère.
        if unsafe { SetWindowRgn(self.handle, Some(region), true) } == 0 {
            // SAFETY : région créée ici, refusée par Windows, donc toujours à nous.
            let _ = unsafe { DeleteObject(HGDIOBJ(region.0)) };
            return Err(Error::from_thread());
        }
        self.placed = Some(placement);
        Ok(())
    }

    fn set_alpha(&mut self, alpha: u8) -> Result<()> {
        if self.alpha == Some(alpha) {
            return Ok(());
        }
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        unsafe { SetLayeredWindowAttributes(self.handle, COLORREF(0), alpha, LWA_ALPHA)? };
        self.alpha = Some(alpha);
        Ok(())
    }

    /// Affiche la fenêtre sans l'activer. Renvoie `true` si elle vient d'apparaître.
    fn show(&mut self) -> bool {
        if self.is_shown {
            return false;
        }
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        let _ = unsafe { ShowWindow(self.handle, SW_SHOWNOACTIVATE) };
        self.is_shown = true;
        true
    }

    fn hide(&mut self) {
        if self.is_shown {
            // SAFETY : la fenêtre appartient à cet objet et reste valide.
            let _ = unsafe { ShowWindow(self.handle, SW_HIDE) };
            self.is_shown = false;
        }
    }

    fn raise(&self) {
        if self.is_shown {
            // SAFETY : la fenêtre appartient à cet objet et reste valide.
            let _ = unsafe {
                SetWindowPos(
                    self.handle,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )
            };
        }
    }
}

impl Drop for DarkWindow {
    fn drop(&mut self) {
        // SAFETY : fenêtre créée par ce fil, qui la détruit ici.
        let _ = unsafe { DestroyWindow(self.handle) };
    }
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
            progress: 0.0,
            last_tick: None,
            cursor: None,
            screens: Vec::new(),
            last_screens_refresh: None,
            windows: Vec::new(),
            instance,
            background,
        })
    }

    /// Avance le fondu d'une image : assombrit tous les écrans (cercle clair sur celui du curseur)
    /// quand `is_on`, les rend à la normale sinon, et masque les fenêtres une fois le fondu fini.
    /// Renvoie `true` quand une fenêtre vient d'apparaître (elle doit alors repasser sous l'anneau).
    /// Sans position de curseur, le cercle reste au dernier endroit connu.
    pub fn update(&mut self, is_on: bool, cursor: Option<POINT>, now: Instant) -> bool {
        let elapsed = self
            .last_tick
            .replace(now)
            .map_or(0.0, |previous| now.duration_since(previous).as_secs_f32());
        self.progress = advance_fade(self.progress, is_on, elapsed);
        if !is_on && self.progress <= 0.0 {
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
        self.progress <= 0.0 && self.windows.iter().all(|window| !window.is_shown)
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
        let alpha = self.spotlight.alpha_at(self.progress);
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
        // SAFETY : classe et brosse ont été créées par ce fil, qui les retire ici.
        unsafe {
            let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(self.instance));
            let _ = DeleteObject(HGDIOBJ(self.background.0));
        }
    }
}

/// Région de l'écran entier moins le cercle clair (coordonnées relatives à la fenêtre).
fn dark_region(width: i32, height: i32, hole: Option<HoleBounds>) -> HRGN {
    // SAFETY : régions créées ici ; le cercle est libéré après la combinaison, le résultat est rendu.
    unsafe {
        let region = CreateRectRgn(0, 0, width, height);
        if let Some(hole) = hole {
            let circle = CreateEllipticRgn(hole.left, hole.top, hole.right, hole.bottom);
            CombineRgn(Some(region), Some(region), Some(circle), RGN_DIFF);
            let _ = DeleteObject(HGDIOBJ(circle.0));
        }
        region
    }
}

fn register_class(instance: HINSTANCE, background: HBRUSH) -> Result<()> {
    let class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(window_procedure),
        hInstance: instance,
        hbrBackground: background,
        lpszClassName: WINDOW_CLASS_NAME,
        ..Default::default()
    };
    // SAFETY : `class` ne contient que des valeurs statiques ou copiées, valides pendant l'appel.
    if unsafe { RegisterClassExW(&class) } == 0 {
        return Err(Error::from_thread());
    }
    Ok(())
}
