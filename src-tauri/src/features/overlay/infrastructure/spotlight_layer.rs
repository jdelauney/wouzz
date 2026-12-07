// Le projecteur à l'écran : une fenêtre sombre à opacité uniforme, de la taille de l'écran du
// curseur, percée d'une région ronde (`SetWindowRgn`) qui suit le curseur. Aucun pixel n'est
// redessiné : seule la région est recalculée, et seulement quand le curseur ou l'écran change.
// Mêmes styles que le calque : transparente aux clics, jamais active, jamais exclue de la capture.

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

use super::screen::{STANDARD_DPI, monitor_bounds, monitor_dpi};
use crate::features::overlay::domain::spotlight::{HoleBounds, Spotlight};

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzSpotlightWindow");
/// `--graphite-950` (0x09, 0x09, 0x0b) en `COLORREF` (0x00BBGGRR) : le noir de l'écran assombri.
const DARK_COLOR: COLORREF = COLORREF(0x000b_0909);

/// Ce qui a été posé en dernier : sert à ne recalculer la région que si quelque chose change.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Placement {
    screen: (i32, i32, i32, i32),
    hole: HoleBounds,
}

pub struct SpotlightLayer {
    spotlight: Spotlight,
    placed: Option<Placement>,
    is_shown: bool,
    handle: HWND,
    instance: HINSTANCE,
    background: HBRUSH,
}

/// La fenêtre n'a aucun message à traiter elle-même : Windows peint le fond de la classe.
extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY : paramètres transmis tels que Windows les a donnés à la procédure de fenêtre.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

impl SpotlightLayer {
    /// Crée la fenêtre sombre (masquée), avec son opacité uniforme.
    pub fn create(spotlight: Spotlight) -> Result<Self> {
        // SAFETY : appel Win32 sans pointeur à garder ; `None` désigne l'exécutable courant.
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None)? }.into();
        // SAFETY : la brosse appartient à cet objet, qui la supprime à sa destruction.
        let background = unsafe { CreateSolidBrush(DARK_COLOR) };
        let handle = match register_and_create(instance, background) {
            Ok(handle) => handle,
            Err(error) => {
                // SAFETY : brosse créée juste au-dessus, jamais confiée à une classe enregistrée.
                let _ = unsafe { DeleteObject(HGDIOBJ(background.0)) };
                return Err(error);
            }
        };
        let layer = Self {
            spotlight,
            placed: None,
            is_shown: false,
            handle,
            instance,
            background,
        };
        // SAFETY : la fenêtre est valide ; en cas d'échec, `layer` se détruit proprement (Drop).
        unsafe { SetLayeredWindowAttributes(handle, COLORREF(0), spotlight.alpha(), LWA_ALPHA)? };
        Ok(layer)
    }

    /// Assombrit l'écran du curseur sauf un cercle autour de lui, et l'affiche s'il ne l'était pas.
    /// Renvoie `true` quand la fenêtre vient d'apparaître (elle doit alors repasser sous l'anneau).
    pub fn show_around(&mut self, cursor: POINT) -> bool {
        let Some(screen) = monitor_bounds(cursor) else {
            return false;
        };
        let scale = monitor_dpi(cursor) as f32 / STANDARD_DPI as f32;
        let hole = self
            .spotlight
            .hole_around(cursor.x - screen.left, cursor.y - screen.top, scale);
        let placement = Placement {
            screen: (screen.left, screen.top, screen.right, screen.bottom),
            hole,
        };
        if self.placed != Some(placement) {
            if self.place(screen, hole).is_err() {
                return false;
            }
            self.placed = Some(placement);
        }
        if self.is_shown {
            return false;
        }
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        let _ = unsafe { ShowWindow(self.handle, SW_SHOWNOACTIVATE) };
        self.is_shown = true;
        true
    }

    pub fn hide(&mut self) {
        if self.is_shown {
            // SAFETY : la fenêtre appartient à cet objet et reste valide.
            let _ = unsafe { ShowWindow(self.handle, SW_HIDE) };
            self.is_shown = false;
        }
    }

    /// Remet la fenêtre au premier plan sans l'activer. Elle doit être remise AVANT l'anneau, les
    /// ondes et le bandeau : chaque remise passe au-dessus des précédentes.
    pub fn raise(&self) {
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

    /// Cale la fenêtre sur l'écran et lui donne la région « écran moins cercle ».
    fn place(&self, screen: RECT, hole: HoleBounds) -> Result<()> {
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
        Ok(())
    }
}

impl Drop for SpotlightLayer {
    fn drop(&mut self) {
        // SAFETY : fenêtre, classe et brosse ont été créées par ce fil, qui les retire ici.
        unsafe {
            let _ = DestroyWindow(self.handle);
            let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(self.instance));
            let _ = DeleteObject(HGDIOBJ(self.background.0));
        }
    }
}

/// Région de l'écran entier moins le cercle clair (coordonnées relatives à la fenêtre).
fn dark_region(width: i32, height: i32, hole: HoleBounds) -> HRGN {
    // SAFETY : régions créées ici ; le cercle est libéré après la combinaison, le résultat est rendu.
    unsafe {
        let region = CreateRectRgn(0, 0, width, height);
        let circle = CreateEllipticRgn(hole.left, hole.top, hole.right, hole.bottom);
        CombineRgn(Some(region), Some(region), Some(circle), RGN_DIFF);
        let _ = DeleteObject(HGDIOBJ(circle.0));
        region
    }
}

fn register_and_create(instance: HINSTANCE, background: HBRUSH) -> Result<HWND> {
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
    let styles =
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
    // SAFETY : la classe est enregistrée ; les chaînes sont statiques.
    let created = unsafe {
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
        )
    };
    if created.is_err() {
        // SAFETY : la classe vient d'être enregistrée avec cette instance.
        let _ = unsafe { UnregisterClassW(WINDOW_CLASS_NAME, Some(instance)) };
    }
    created
}
