// Surveille l'écran où le créateur travaille, pour le démarrage depuis le menu de l'icône : au
// moment du clic, le curseur est sur la barre des tâches (ou sur le menu), pas sur l'écran de travail.
// Un relevé toutes les 50 ms suffit et ne pèse rien ; le choix (rester posé) est dans le domaine.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GetAncestor, GetClassNameW, WindowFromPoint,
};

use super::system_context::screen_of_handle;
use crate::features::overlay::infrastructure::screen::{cursor_position, work_area};
use crate::features::recording::ScreenTarget;
use crate::features::recording::domain::screen_memory::ScreenMemory;

const POLL_DELAY: Duration = Duration::from_millis(50);

/// Fenêtres qui ne disent rien du travail du créateur : menus (dont celui de l'icône), barres des
/// tâches (masquées automatiquement, elles recouvrent la zone utile) et débordement de la zone de
/// notification.
const IGNORED_CLASSES: [&str; 5] = [
    "#32768",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
];

/// Garde en mémoire l'écran où le curseur s'est posé en dernier. Le fil de relevé s'arrête quand
/// la dernière copie est lâchée.
#[derive(Clone)]
pub struct ScreenWatch {
    memory: Arc<Mutex<ScreenMemory<isize>>>,
}

impl ScreenWatch {
    pub fn start() -> Self {
        let memory = Arc::new(Mutex::new(ScreenMemory::new()));
        let weak = Arc::downgrade(&memory);
        // Un fil qui ne démarre pas laisse la mémoire vide : le démarrage se rabat sur le curseur.
        let _ = thread::Builder::new()
            .name("wouzz-screen-watch".into())
            .spawn(move || poll(&weak));
        Self { memory }
    }

    /// L'écran où le créateur travaillait ; `None` si le curseur ne s'est encore posé nulle part
    /// ou si cet écran a disparu depuis.
    pub fn working_screen(&self) -> Option<ScreenTarget> {
        let handle = lock(&self.memory).settled()?;
        screen_of_handle(handle)
    }
}

fn lock(memory: &Mutex<ScreenMemory<isize>>) -> MutexGuard<'_, ScreenMemory<isize>> {
    memory.lock().unwrap_or_else(PoisonError::into_inner)
}

fn poll(memory: &Weak<Mutex<ScreenMemory<isize>>>) {
    while let Some(memory) = memory.upgrade() {
        lock(&memory).observe(sampled_screen(), Instant::now());
        drop(memory);
        thread::sleep(POLL_DELAY);
    }
}

/// L'écran du curseur s'il est dans la zone utile et sur autre chose qu'un menu ou une barre des
/// tâches ; `None` sinon.
fn sampled_screen() -> Option<isize> {
    let point = cursor_position()?;
    let area = work_area(point)?;
    let inside =
        (area.left..area.right).contains(&point.x) && (area.top..area.bottom).contains(&point.y);
    if !inside || is_ignored_window(point) {
        return None;
    }
    // SAFETY : appel Win32 sans pointeur à garder.
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    Some(monitor.0 as isize)
}

fn is_ignored_window(point: POINT) -> bool {
    // SAFETY : appels Win32 sans pointeur à garder ; une fenêtre nulle donne une classe vide.
    let root = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
    let mut name = [0u16; 64];
    // SAFETY : `name` vit jusqu'au retour de l'appel.
    let length = unsafe { GetClassNameW(root, &mut name) };
    let name = String::from_utf16_lossy(&name[..usize::try_from(length).unwrap_or(0)]);
    IGNORED_CLASSES.contains(&name.as_str())
}
