// La classe et les fenêtres des annotations : une fenêtre en couches par écran, sur sa propre classe
// pour que le curseur crayon s'affiche dès que la souris la survole. Jamais active, jamais exclue de
// la capture (le trait doit apparaître dans la vidéo). Pendant le maintien de Ctrl + Maj + D la
// fenêtre prend la souris ; sinon elle y est transparente (`LayeredWindow::set_click_through`).
// Le curseur crayon porte le signe de la forme active : un curseur par forme (US-030).

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyIcon, HCURSOR, HICON, HTCLIENT, IDC_ARROW, LoadCursorW,
    RegisterClassExW, SetCursor, UnregisterClassW, WM_SETCURSOR, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use super::annotation_cursor::create_pencil_cursor;
use super::layered_window::LayeredWindow;
use crate::features::overlay::domain::annotation_shape::AnnotationShape;

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzAnnotationWindow");

/// Le curseur crayon à montrer (celui de la forme active), 0 tant qu'aucun n'est choisi. La procédure
/// de fenêtre n'a pas de contexte : l'état est donc global, et un seul calque d'annotations existe.
static ACTIVE_PENCIL: AtomicIsize = AtomicIsize::new(0);

/// La souris est lue par l'état des boutons à chaque image ; la fenêtre ne traite que le curseur :
/// sur sa zone cliente, elle pose le crayon de la forme active (`WM_SETCURSOR`).
extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let pencil = ACTIVE_PENCIL.load(Ordering::Relaxed);
    if message == WM_SETCURSOR && (lparam.0 & 0xFFFF) as u32 == HTCLIENT && pencil != 0 {
        // SAFETY : le curseur est un de ceux de la classe, valide tant que `ACTIVE_PENCIL` le désigne.
        let _ = unsafe { SetCursor(Some(HCURSOR(pencil as *mut c_void))) };
        return LRESULT(1);
    }
    // SAFETY : paramètres transmis tels que Windows les a donnés à la procédure de fenêtre.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// La classe des fenêtres d'annotation et ses curseurs crayon (un par forme, dans l'ordre de
/// `AnnotationShape::ALL`). Les fenêtres créées par `create_window` doivent être détruites avant elle.
pub struct AnnotationClass {
    instance: HINSTANCE,
    pencils: Vec<HCURSOR>,
}

impl AnnotationClass {
    pub fn register() -> Result<Self> {
        // SAFETY : appel Win32 sans pointeur à garder ; `None` désigne l'exécutable courant.
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None)? }.into();
        let pencils = create_pencils()?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_procedure),
            hInstance: instance,
            hCursor: pencils[0],
            lpszClassName: WINDOW_CLASS_NAME,
            ..Default::default()
        };
        // SAFETY : `class` ne contient que des valeurs statiques ou copiées, valides pendant l'appel.
        if unsafe { RegisterClassExW(&class) } == 0 {
            let error = Error::from_thread();
            pencils.into_iter().for_each(destroy_cursor);
            return Err(error);
        }
        Ok(Self { instance, pencils })
    }

    /// Crée une fenêtre (masquée, transparente aux clics) pour un écran.
    pub fn create_window(&self) -> Result<LayeredWindow> {
        let styles =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        // SAFETY : la classe est enregistrée ; les chaînes sont statiques.
        let handle = unsafe {
            CreateWindowExW(
                styles,
                WINDOW_CLASS_NAME,
                w!("Wouzz – annotations"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(self.instance),
                None,
            )?
        };
        Ok(LayeredWindow::from_handle(handle, self.instance))
    }

    /// Choisit le crayon de `shape` pour les fenêtres, sans toucher au curseur actuel.
    pub fn select_pencil(&self, shape: AnnotationShape) {
        let pencil = self.pencils[usize::from(shape.index())];
        ACTIVE_PENCIL.store(pencil.0 as isize, Ordering::Relaxed);
    }

    /// Choisit le crayon de `shape` et le montre tout de suite : sans cela, il attend le prochain
    /// mouvement de la souris.
    pub fn show_pencil(&self, shape: AnnotationShape) {
        self.select_pencil(shape);
        let pencil = self.pencils[usize::from(shape.index())];
        // SAFETY : le curseur appartient à cet objet et reste valide.
        let _ = unsafe { SetCursor(Some(pencil)) };
    }

    /// Rend la flèche à la fin du maintien : sans cela, le crayon reste jusqu'au prochain mouvement.
    pub fn show_arrow(&self) {
        // SAFETY : curseur système partagé, jamais à détruire.
        if let Ok(arrow) = unsafe { LoadCursorW(None, IDC_ARROW) } {
            // SAFETY : `arrow` vient d'être chargé et reste valide.
            let _ = unsafe { SetCursor(Some(arrow)) };
        }
    }
}

impl Drop for AnnotationClass {
    fn drop(&mut self) {
        ACTIVE_PENCIL.store(0, Ordering::Relaxed);
        // SAFETY : classe enregistrée par ce fil, retirée une fois les fenêtres détruites.
        let _ = unsafe { UnregisterClassW(WINDOW_CLASS_NAME, Some(self.instance)) };
        self.pencils.drain(..).for_each(destroy_cursor);
    }
}

/// Un curseur par forme ; si l'un échoue, ceux déjà créés sont détruits.
fn create_pencils() -> Result<Vec<HCURSOR>> {
    let mut pencils = Vec::new();
    for shape in AnnotationShape::ALL {
        match create_pencil_cursor(shape) {
            Ok(pencil) => pencils.push(pencil),
            Err(error) => {
                pencils.into_iter().for_each(destroy_cursor);
                return Err(error);
            }
        }
    }
    Ok(pencils)
}

fn destroy_cursor(cursor: HCURSOR) {
    // SAFETY : curseur créé par `create_pencil_cursor`, jamais partagé hors de cet objet.
    let _ = unsafe { DestroyIcon(HICON(cursor.0)) };
}
