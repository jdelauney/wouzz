// Fil du grossissement : applique à l'écran entier, une image sur 16 ms, la transformation de l'API
// Magnification de Windows (`MagSetFullscreenTransform`). L'API grossit tout l'affichage
// (applications, anneau, effets). Elle doit être appelée depuis le fil qui l'a initialisée, d'où
// ce fil à lui. Au repos (grossissement 1), il n'appelle rien et ne fait que guetter le raccourci.
// Pas de `MagSetInputTransform` : il exige le privilège `uiAccess` (la souris agit donc aux
// coordonnées non grossies), c'est pourquoi le hook souris retient le clic qui arrête le zoom.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Magnification::{
    MagInitialize, MagSetFullscreenTransform, MagUninitialize,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use crate::features::overlay::EffectsState;
use crate::features::overlay::infrastructure::screen::{cursor_position, monitor_bounds};
use crate::features::recording::{Notice, Notifier};
use crate::features::zoom::LiveZoomState;
use crate::features::zoom::domain::live_zoom::{LiveZoom, ScreenRect, api_offsets};
use crate::features::zoom::domain::visible_area::ZoomView;

/// Cadence d'une image du zoom (environ 60 i/s), et guet du raccourci quand le zoom est au repos.
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const IDLE_INTERVAL: Duration = Duration::from_millis(30);

/// Fil du grossissement en marche. `stop` (ou la destruction de l'objet) l'arrête et remet l'écran à
/// la normale. Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, d'où l'arrêt explicite
/// sur l'événement de sortie.
pub struct Magnifier {
    stop: Sender<()>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Magnifier {
    /// Démarre le fil ; il remet d'abord l'écran à 1 (au cas d'un arrêt brutal précédent).
    /// `effects` : effets coupés, le zoom s'arrête (retour en douceur) et le raccourci n'allume rien.
    pub fn start(
        state: LiveZoomState,
        effects: EffectsState,
        notifier: Arc<dyn Notifier>,
    ) -> std::result::Result<Self, String> {
        let (stop, stopped) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("magnifier".to_string())
            .spawn(move || run(&state, &effects, notifier.as_ref(), &stopped))
            .map_err(|error| error.to_string())?;
        Ok(Self {
            stop,
            thread: Mutex::new(Some(thread)),
        })
    }

    /// Demande l'arrêt du fil et l'attend ; l'écran revient à la normale. Sans effet au 2e appel.
    pub fn stop(&self) {
        let thread = self.thread.lock().ok().and_then(|mut slot| slot.take());
        if let Some(thread) = thread {
            let _ = self.stop.send(());
            let _ = thread.join();
        }
    }
}

impl Drop for Magnifier {
    fn drop(&mut self) {
        self.stop();
    }
}

/// À la fin du fil (même sur une panique), le zoom est déclaré arrêté : sans fil pour l'afficher,
/// le hook souris ne doit plus retenir aucun clic.
struct StopOnExit<'a>(&'a LiveZoomState);

impl Drop for StopOnExit<'_> {
    fn drop(&mut self) {
        self.0.stop_if_active();
        self.0.publish_shown(None);
    }
}

/// L'API Magnification ouverte par ce fil. La fermer remet l'écran à 1 puis la libère.
struct MagSession;

impl MagSession {
    fn open() -> std::result::Result<Self, String> {
        // SAFETY : appel Win32 sans pointeur ; la session est fermée par `Drop`, sur ce même fil.
        if unsafe { MagInitialize() }.as_bool() {
            Ok(Self)
        } else {
            Err("MagInitialize a échoué".to_string())
        }
    }

    fn apply(&self, level: f32, offset_x: i32, offset_y: i32) -> bool {
        // SAFETY : appel Win32 sans pointeur, après `MagInitialize`, depuis le fil qui l'a appelé.
        unsafe { MagSetFullscreenTransform(level, offset_x, offset_y) }.as_bool()
    }
}

impl Drop for MagSession {
    fn drop(&mut self) {
        let _ = self.apply(1.0, 0, 0);
        // SAFETY : appel Win32 sans pointeur, après un `MagInitialize` réussi du même fil.
        let _ = unsafe { MagUninitialize() };
    }
}

/// Ce que le fil fait avancer à chaque image : le zoom, et l'API Magnification quand elle est ouverte.
struct Driver<'a> {
    state: &'a LiveZoomState,
    effects: &'a EffectsState,
    notifier: &'a dyn Notifier,
    zoom: LiveZoom,
    session: Option<MagSession>,
}

impl Driver<'_> {
    /// Une image : suit l'état du zoom, fait avancer le fondu, puis affiche l'image ou se met au repos.
    fn step(&mut self, elapsed: Duration) {
        if !self.effects.is_active() {
            // Effets coupés : le zoom s'arrête, le fondu ramène l'écran à la normale.
            self.state.stop_if_active();
        }
        self.zoom.set_target(self.state.target_level());
        self.zoom.set_zooming(self.state.is_on());
        if !self.zoom.is_at_rest() {
            self.zoom.advance(elapsed.as_secs_f32());
        }
        if self.zoom.is_at_rest() {
            self.session = None;
            self.state.publish_shown(None);
        } else if !self.show_frame() {
            self.give_up();
        }
    }

    /// L'écran ne peut pas être grossi : le zoom s'arrête (le clic ne sera plus retenu) et le créateur
    /// en est prévenu une fois.
    fn give_up(&mut self) {
        self.state.stop_if_active();
        self.state.publish_shown(None);
        self.session = None;
        self.zoom = LiveZoom::new(self.state.target_level());
        self.notifier.notify(Notice::ZoomUnavailable);
    }

    /// Applique l'image courante du zoom (ouvre l'API au besoin) et la publie pour l'enregistrement.
    /// `false` si Windows la refuse. L'écran est celui du curseur, recalculé à chaque image : le zoom
    /// le suit d'un écran à l'autre.
    fn show_frame(&mut self) -> bool {
        if self.session.is_none() {
            match MagSession::open() {
                Ok(opened) => self.session = Some(opened),
                Err(reason) => {
                    eprintln!("zoom en direct indisponible : {reason}");
                    return false;
                }
            }
        }
        let Some(screen) = cursor_screen() else {
            // Curseur introuvable (bureau verrouillé) : on garde l'image précédente.
            return true;
        };
        let frame = self.zoom.frame(screen.0, screen.1);
        // La vue publiée reste en pixels du bureau ; seule l'API reçoit les décalages convertis.
        let (offset_x, offset_y) = api_offsets(frame, virtual_screen_origin());
        let applied = self
            .session
            .as_ref()
            .is_some_and(|open| open.apply(frame.level, offset_x, offset_y));
        if applied {
            self.state.publish_shown(Some(ZoomView {
                frame,
                screen: screen.1,
            }));
        } else {
            eprintln!("zoom en direct : Windows a refusé la transformation");
        }
        applied
    }
}

/// Corps du fil : une image toutes les 16 ms (30 ms au repos) jusqu'à la demande d'arrêt.
fn run(
    state: &LiveZoomState,
    effects: &EffectsState,
    notifier: &dyn Notifier,
    stopped: &Receiver<()>,
) {
    let _guard = StopOnExit(state);
    // Les positions du curseur sont en pixels réels de chaque écran seulement si le fil connaît l'échelle.
    // SAFETY : réglage du fil courant, sans pointeur.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    // Un arrêt brutal précédent a pu laisser l'écran grossi : on le remet à 1 (la fermeture le fait).
    drop(MagSession::open());
    let mut driver = Driver {
        state,
        effects,
        notifier,
        zoom: LiveZoom::new(state.target_level()),
        session: None,
    };
    let mut last = Instant::now();
    loop {
        let wait = if driver.session.is_some() {
            FRAME_INTERVAL
        } else {
            IDLE_INTERVAL
        };
        if !matches!(stopped.recv_timeout(wait), Err(RecvTimeoutError::Timeout)) {
            break;
        }
        let elapsed = last.elapsed();
        last = Instant::now();
        driver.step(elapsed);
    }
}

/// Coin haut-gauche du bureau virtuel (tous les écrans), en pixels : l'origine dont l'API a besoin.
fn virtual_screen_origin() -> (i32, i32) {
    // SAFETY : appel Win32 sans pointeur, sans état.
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
        )
    }
}

/// Position du curseur et écran qui la porte, en pixels du bureau.
fn cursor_screen() -> Option<((i32, i32), ScreenRect)> {
    let cursor = cursor_position()?;
    let bounds = monitor_bounds(cursor)?;
    Some((
        (cursor.x, cursor.y),
        ScreenRect {
            left: bounds.left,
            top: bounds.top,
            right: bounds.right,
            bottom: bounds.bottom,
        },
    ))
}
