// La classe et les fenêtres des annotations : une fenêtre en couches par écran, sur sa propre classe
// pour que le curseur crayon s'affiche dès que la souris la survole. Jamais active, jamais exclue de
// la capture (le trait doit apparaître dans la vidéo). Pendant le maintien de Ctrl + Maj + D la
// fenêtre prend la souris ; sinon elle y est transparente (`LayeredWindow::set_click_through`).

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyIcon, HCURSOR, HICON, IDC_ARROW, LoadCursorW,
    RegisterClassExW, SetCursor, UnregisterClassW, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use super::annotation_cursor::create_pencil_cursor;
use super::layered_window::LayeredWindow;

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzAnnotationWindow");

/// Les fenêtres n'ont aucun message à traiter elles-mêmes : le curseur de la classe est posé par
/// Windows (`WM_SETCURSOR`), la souris est lue par l'état des boutons à chaque image.
extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY : paramètres transmis tels que Windows les a donnés à la procédure de fenêtre.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// La classe des fenêtres d'annotation et son curseur crayon. Les fenêtres créées par `create_window`
/// doivent être détruites avant elle.
pub struct AnnotationClass {
    instance: HINSTANCE,
    pencil: HCURSOR,
}

impl AnnotationClass {
    pub fn register() -> Result<Self> {
        // SAFETY : appel Win32 sans pointeur à garder ; `None` désigne l'exécutable courant.
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None)? }.into();
        let pencil = create_pencil_cursor()?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_procedure),
            hInstance: instance,
            hCursor: pencil,
            lpszClassName: WINDOW_CLASS_NAME,
            ..Default::default()
        };
        // SAFETY : `class` ne contient que des valeurs statiques ou copiées, valides pendant l'appel.
        if unsafe { RegisterClassExW(&class) } == 0 {
            let error = Error::from_thread();
            destroy_cursor(pencil);
            return Err(error);
        }
        Ok(Self { instance, pencil })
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

    /// Montre le crayon tout de suite : sans cela, il attend le prochain mouvement de la souris.
    pub fn show_pencil(&self) {
        // SAFETY : le curseur appartient à cet objet et reste valide.
        let _ = unsafe { SetCursor(Some(self.pencil)) };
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
        // SAFETY : classe enregistrée par ce fil, retirée une fois les fenêtres détruites.
        let _ = unsafe { UnregisterClassW(WINDOW_CLASS_NAME, Some(self.instance)) };
        destroy_cursor(self.pencil);
    }
}

fn destroy_cursor(cursor: HCURSOR) {
    // SAFETY : curseur créé par `create_pencil_cursor`, jamais partagé hors de cet objet.
    let _ = unsafe { DestroyIcon(HICON(cursor.0)) };
}
