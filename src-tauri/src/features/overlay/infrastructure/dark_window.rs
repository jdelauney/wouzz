// La fenêtre sombre d'un écran du projecteur : transparente aux clics, jamais active, jamais exclue
// de la capture (mêmes styles que le calque). Aucun pixel n'est redessiné : seuls sa région (écran
// moins cercle) et son opacité changent. L'ordre d'empilement n'est réglé que par `raise` : `place`
// n'y touche pas, sinon le projecteur passerait au-dessus de l'anneau, des ondes et du bandeau.

use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateEllipticRgn, CreateRectRgn, DeleteObject, HBRUSH, HGDIOBJ, HRGN, RGN_DIFF,
    SetWindowRgn,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOPMOST, LWA_ALPHA, RegisterClassExW,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SetLayeredWindowAttributes, SetWindowPos, ShowWindow, UnregisterClassW, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use crate::features::overlay::domain::spotlight::HoleBounds;

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzSpotlightWindow");

/// Ce qui a été posé en dernier sur une fenêtre : sert à ne recalculer la région que si quelque
/// chose change. Sans cercle, la fenêtre couvre son écran entier.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Placement {
    screen: (i32, i32, i32, i32),
    hole: Option<HoleBounds>,
}

/// La fenêtre sombre d'un écran.
pub struct DarkWindow {
    handle: HWND,
    placed: Option<Placement>,
    alpha: Option<u8>,
    is_shown: bool,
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

/// Enregistre la classe des fenêtres sombres, peinte avec `background`.
pub fn register_class(instance: HINSTANCE, background: HBRUSH) -> Result<()> {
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

/// Retire la classe ; à appeler une fois toutes les fenêtres détruites.
pub fn unregister_class(instance: HINSTANCE) {
    // SAFETY : classe enregistrée par ce fil, qui la retire ici.
    let _ = unsafe { UnregisterClassW(WINDOW_CLASS_NAME, Some(instance)) };
}

impl DarkWindow {
    pub fn create(instance: HINSTANCE) -> Result<Self> {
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

    pub fn is_shown(&self) -> bool {
        self.is_shown
    }

    /// Cale la fenêtre sur l'écran et lui donne la région « écran moins cercle ». L'ordre
    /// d'empilement ne change pas (`SWP_NOZORDER`) ; position et taille non plus quand seul le
    /// cercle bouge.
    pub fn place(&mut self, screen: RECT, hole: Option<HoleBounds>) -> Result<()> {
        let placement = Placement {
            screen: (screen.left, screen.top, screen.right, screen.bottom),
            hole,
        };
        if self.placed == Some(placement) {
            return Ok(());
        }
        let (width, height) = (screen.right - screen.left, screen.bottom - screen.top);
        let is_screen_unchanged = self.placed.map(|placed| placed.screen) == Some(placement.screen);
        let flags = if is_screen_unchanged {
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE
        } else {
            SWP_NOACTIVATE | SWP_NOZORDER
        };
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        unsafe {
            SetWindowPos(
                self.handle,
                None,
                screen.left,
                screen.top,
                width,
                height,
                flags,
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

    pub fn set_alpha(&mut self, alpha: u8) -> Result<()> {
        if self.alpha == Some(alpha) {
            return Ok(());
        }
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        unsafe { SetLayeredWindowAttributes(self.handle, COLORREF(0), alpha, LWA_ALPHA)? };
        self.alpha = Some(alpha);
        Ok(())
    }

    /// Affiche la fenêtre sans l'activer. Renvoie `true` si elle vient d'apparaître : elle est alors
    /// au-dessus de tout, et doit être remise sous l'anneau (`raise`, avant les autres calques).
    pub fn show(&mut self) -> bool {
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

    /// Seul endroit qui règle l'empilement : la fenêtre passe au-dessus des précédentes.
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
}

impl Drop for DarkWindow {
    fn drop(&mut self) {
        // SAFETY : fenêtre créée par ce fil, qui la détruit ici.
        let _ = unsafe { DestroyWindow(self.handle) };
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
