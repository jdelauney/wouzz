// Fenêtre Win32 du calque : transparente aux clics, jamais active, absente de la barre des tâches.
// Le calque n'est volontairement PAS exclu de la capture : il doit apparaître dans les vidéos.

use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST,
    RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, ULW_ALPHA, UnregisterClassW, UpdateLayeredWindow,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use crate::features::overlay::domain::ring::Bounds;

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzOverlayWindow");
const FULLY_OPAQUE: u8 = 255;

/// Le calque n'a aucun message à traiter lui-même : Windows s'en charge par défaut.
extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY : paramètres transmis tels que Windows les a donnés à la procédure de fenêtre.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

pub struct LayeredWindow {
    handle: HWND,
    instance: HINSTANCE,
    /// Seule la fenêtre qui a enregistré la classe la retire à sa destruction.
    owns_class: bool,
}

impl LayeredWindow {
    /// Crée la première fenêtre (elle enregistre la classe), carrée, à `size` pixels de côté
    /// (masquée tant qu'on ne l'affiche pas).
    pub fn create(size: i32) -> Result<Self> {
        // SAFETY : appel Win32 sans pointeur à garder ; `None` désigne l'exécutable courant.
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None)? }.into();
        register_class(instance)?;
        match create_handle(instance, size) {
            Ok(handle) => Ok(Self {
                handle,
                instance,
                owns_class: true,
            }),
            Err(error) => {
                // SAFETY : la classe vient d'être enregistrée avec cette instance.
                let _ = unsafe { UnregisterClassW(WINDOW_CLASS_NAME, Some(instance)) };
                Err(error)
            }
        }
    }

    /// Crée une fenêtre de plus, sur la classe déjà enregistrée par `create` (qui doit exister).
    pub fn create_additional(size: i32) -> Result<Self> {
        // SAFETY : appel Win32 sans pointeur à garder ; `None` désigne l'exécutable courant.
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None)? }.into();
        let handle = create_handle(instance, size)?;
        Ok(Self {
            handle,
            instance,
            owns_class: false,
        })
    }

    /// Prend en charge une fenêtre en couches créée ailleurs (sur sa propre classe) : elle est
    /// détruite avec cet objet, mais sa classe reste à celui qui l'a enregistrée.
    pub fn from_handle(handle: HWND, instance: HINSTANCE) -> Self {
        Self {
            handle,
            instance,
            owns_class: false,
        }
    }

    /// Rend la fenêtre transparente aux clics (ils passent à l'application dessous) ou, sinon,
    /// lui donne la souris sur ses pixels non totalement transparents.
    pub fn set_click_through(&self, is_click_through: bool) {
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        unsafe {
            let styles = GetWindowLongPtrW(self.handle, GWL_EXSTYLE);
            let transparent = WS_EX_TRANSPARENT.0 as isize;
            let new_styles = if is_click_through {
                styles | transparent
            } else {
                styles & !transparent
            };
            SetWindowLongPtrW(self.handle, GWL_EXSTYLE, new_styles);
        }
    }

    /// Pose l'image carrée du contexte `source` (transparence par pixel) à la position voulue.
    pub fn present(&self, source: HDC, bounds: Bounds) -> Result<()> {
        self.present_rect(
            source,
            POINT {
                x: bounds.left,
                y: bounds.top,
            },
            SIZE {
                cx: bounds.size,
                cy: bounds.size,
            },
        )
    }

    /// Pose l'image du contexte `source`, de la taille `size`, avec son coin haut gauche en `position`.
    pub fn present_rect(&self, source: HDC, position: POINT, size: SIZE) -> Result<()> {
        let source_origin = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: FULLY_OPAQUE,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY : la fenêtre et le contexte de l'image sont valides le temps de l'appel ;
        // les pointeurs passés visent des variables locales qui vivent jusqu'à son retour.
        unsafe {
            UpdateLayeredWindow(
                self.handle,
                None,
                Some(&position),
                Some(&size),
                Some(source),
                Some(&source_origin),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }

    /// Affiche sans activer : le calque ne prend jamais le focus.
    pub fn show(&self) {
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        let _ = unsafe { ShowWindow(self.handle, SW_SHOWNOACTIVATE) };
    }

    pub fn hide(&self) {
        // SAFETY : la fenêtre appartient à cet objet et reste valide.
        let _ = unsafe { ShowWindow(self.handle, SW_HIDE) };
    }

    /// Remet le calque au premier plan sans l'activer : le menu Démarrer ou la barre des
    /// tâches l'ont peut-être recouvert.
    pub fn raise(&self) {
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

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        // SAFETY : la fenêtre a été créée par ce fil, qui est aussi celui qui la détruit.
        unsafe {
            let _ = DestroyWindow(self.handle);
            if self.owns_class {
                let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(self.instance));
            }
        }
    }
}

fn register_class(instance: HINSTANCE) -> Result<()> {
    let class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(window_procedure),
        hInstance: instance,
        lpszClassName: WINDOW_CLASS_NAME,
        ..Default::default()
    };
    // SAFETY : `class` ne contient que des valeurs statiques ou copiées, valides pendant l'appel.
    if unsafe { RegisterClassExW(&class) } == 0 {
        return Err(Error::from_thread());
    }
    Ok(())
}

fn create_handle(instance: HINSTANCE, size: i32) -> Result<HWND> {
    let styles =
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
    // SAFETY : la classe est enregistrée ; les chaînes sont statiques.
    unsafe {
        CreateWindowExW(
            styles,
            WINDOW_CLASS_NAME,
            w!("Wouzz – calque d'effets"),
            WS_POPUP,
            0,
            0,
            size,
            size,
            None,
            None,
            Some(instance),
            None,
        )
    }
}
