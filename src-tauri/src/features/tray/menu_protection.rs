// Le menu de l'icône est une fenêtre de Wouzz (classe « #32768 ») : sans protection, il serait
// dans la vidéo quand le créateur l'ouvre pendant un enregistrement. Un hook d'événement Windows
// prévient à chaque ouverture d'un menu de notre processus ; on l'exclut alors de la capture
// (`WDA_EXCLUDEFROMCAPTURE`, la même protection que les fenêtres de contrôle de Tauri).
// Le hook se pose sur le fil principal, celui qui affiche le menu et pompe ses messages.
// Seule la variable de développement (debug uniquement, voir `capture_protection`) lève cette protection.

use crate::features::recording::infrastructure::capture_protection::capture_protection_enabled;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_MENUPOPUPSTART, EnumThreadWindows, GetClassNameW, SetWindowDisplayAffinity,
    WDA_EXCLUDEFROMCAPTURE, WINEVENT_OUTOFCONTEXT,
};
use windows::core::BOOL;

/// Classe des fenêtres de menu de Windows.
const MENU_CLASS: &str = "#32768";

/// Hook en place. Il doit être retiré depuis le fil qui l'a posé (le fil principal).
/// Le numéro du hook est gardé en entier : un pointeur brut ne peut pas être partagé entre fils.
pub struct MenuCaptureGuard {
    hook: isize,
}

impl MenuCaptureGuard {
    /// Pose le hook. `Err` si Windows le refuse : les menus resteraient visibles dans la vidéo.
    pub fn install() -> Result<Self, String> {
        // SAFETY : le rappel est une fonction statique ; `OUTOFCONTEXT` le fait appeler depuis la
        // boucle de messages de ce fil, sans DLL injectée ; seuls les menus de Wouzz sont signalés.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_MENUPOPUPSTART,
                EVENT_SYSTEM_MENUPOPUPSTART,
                None,
                Some(on_menu_popup),
                GetCurrentProcessId(),
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if hook.is_invalid() {
            return Err("le hook d'ouverture des menus a été refusé".to_string());
        }
        Ok(Self {
            hook: hook.0 as isize,
        })
    }

    /// Retire le hook (à appeler depuis le fil qui l'a posé).
    pub fn remove(&self) {
        // SAFETY : le numéro vient de `SetWinEventHook`, et n'est retiré qu'ici.
        let _ = unsafe { UnhookWinEvent(HWINEVENTHOOK(self.hook as *mut _)) };
    }
}

/// Un menu de Wouzz vient de s'ouvrir : on exclut de la capture tous les menus de ce fil. On ne
/// se fie pas à la fenêtre que l'événement désigne (elle varie selon le menu) : on cherche les
/// fenêtres de menu du fil, qui est celui qui vient d'en ouvrir un.
unsafe extern "system" fn on_menu_popup(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _window: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // SAFETY : le rappel est une fonction statique ; aucun état n'est passé (`LPARAM(0)`).
    let _ = unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(protect_if_menu), LPARAM(0)) };
}

unsafe extern "system" fn protect_if_menu(window: HWND, _param: LPARAM) -> BOOL {
    if capture_protection_enabled() && is_menu_window(window) {
        // SAFETY : fenêtre de notre processus (seul le propriétaire peut changer cette option).
        if let Err(error) = unsafe { SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE) } {
            // Seule la raison technique est journalisée ; le menu reste utilisable.
            eprintln!("menu de l'icône non protégé de la capture : {error}");
        }
    }
    BOOL(1)
}

fn is_menu_window(window: HWND) -> bool {
    let mut name = [0u16; 16];
    // SAFETY : `name` vit jusqu'au retour de l'appel.
    let length = unsafe { GetClassNameW(window, &mut name) };
    usize::try_from(length)
        .ok()
        .and_then(|length| name.get(..length))
        .is_some_and(|class| String::from_utf16_lossy(class) == MENU_CLASS)
}
