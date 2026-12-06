// Calque d'effets Windows : une petite fenêtre Win32 transparente, toujours au-dessus, qui laisse
// passer clics et saisie, dessinée en Direct2D et déplacée sur le curseur à chaque image.
// Hors WebView, pour rester fluide et laisser passer les clics de façon fiable.
// La fenêtre est dans `layered_window`, l'image de l'anneau dans `ring_bitmap`, les ondes de clic
// dans `wave_layer` ; ici, le fil et la boucle qui suivent le curseur et lancent les ondes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, DispatchMessageW, GetCursorInfo, GetCursorPos, MSG, PM_REMOVE,
    PeekMessageW, TranslateMessage,
};
use windows::core::Result;

use super::layered_window::LayeredWindow;
use super::ring_bitmap::RingBitmap;
use super::wave_layer::WaveLayer;
use crate::features::input::ClickEvent;
use crate::features::overlay::EffectsState;
use crate::features::overlay::domain::click_wave::ClickWave;
use crate::features::overlay::domain::ring::Ring;

/// Attente quand le compositeur de Windows ne donne pas le rythme (DwmFlush en échec).
const FALLBACK_FRAME_DELAY: Duration = Duration::from_millis(16);
/// Pause entre deux vérifications quand les effets sont coupés.
const HIDDEN_POLL_DELAY: Duration = Duration::from_millis(50);
/// Délai entre deux remises du calque au premier plan.
const RAISE_INTERVAL: Duration = Duration::from_millis(100);
/// Résolution d'un écran à 100 % d'échelle.
const STANDARD_DPI: u32 = 96;

/// Ce que le calque lit à chaque image : l'état des effets et les clics à marquer.
struct Feeds {
    effects: EffectsState,
    clicks: Receiver<ClickEvent>,
}

/// Calque d'effets en marche. `stop` (ou la destruction de l'objet) arrête et attend son fil.
/// Tauri quitte par `std::process::exit` : `Drop` ne tourne pas à la fermeture de l'application,
/// d'où l'arrêt explicite, appelé sur l'événement de sortie.
pub struct OverlayWindow {
    stop_requested: Arc<AtomicBool>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl OverlayWindow {
    /// Démarre le calque dans son propre fil (la boucle de messages d'une fenêtre Win32
    /// appartient au fil qui l'a créée) et attend qu'il soit prêt.
    /// `clicks` apporte les appuis du bouton gauche, qui donnent chacun une onde.
    /// Renvoie la raison de l'échec si la fenêtre ou l'image n'ont pas pu être créées.
    pub fn start(
        ring: Ring,
        effects: EffectsState,
        clicks: Receiver<ClickEvent>,
    ) -> std::result::Result<Self, String> {
        let stop_requested = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop_requested);
        let (ready_sender, ready_receiver) = mpsc::channel();
        let feeds = Feeds { effects, clicks };
        let thread = thread::spawn(move || {
            run(&ring, &feeds, &thread_stop, &ready_sender);
        });
        match ready_receiver.recv() {
            Ok(Ok(())) => Ok(Self {
                stop_requested,
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(reason)) => {
                let _ = thread.join();
                Err(reason)
            }
            Err(_) => Err("le fil du calque s'est arrêté avant d'être prêt".to_string()),
        }
    }

    /// Lève le drapeau d'arrêt et attend la fin du fil (fenêtre détruite). Sans effet au 2e appel.
    pub fn stop(&self) {
        self.stop_requested.store(true, Ordering::Relaxed);
        let thread = self.thread.lock().ok().and_then(|mut slot| slot.take());
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

impl Drop for OverlayWindow {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Corps du fil : prépare la boucle, dit au fil appelant si c'est prêt, puis la fait tourner.
fn run(
    ring: &Ring,
    feeds: &Feeds,
    stop_requested: &AtomicBool,
    ready: &mpsc::Sender<std::result::Result<(), String>>,
) {
    // Le calque doit connaître les pixels réels de chaque écran, quelle que soit son échelle.
    // SAFETY : réglage du fil courant, sans pointeur.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    match OverlayLoop::new(ring) {
        Ok(mut overlay) => {
            let _ = ready.send(Ok(()));
            overlay.run(feeds, stop_requested);
        }
        Err(error) => {
            let _ = ready.send(Err(error.to_string()));
        }
    }
}

/// Anneau et son image, pour l'échelle d'un écran donné.
struct ScaledRing {
    dpi: u32,
    ring: Ring,
    bitmap: RingBitmap,
}

impl ScaledRing {
    fn render(base: &Ring, dpi: u32) -> Result<Self> {
        let ring = base.scaled(dpi as f32 / STANDARD_DPI as f32);
        let bitmap = RingBitmap::render(&ring)?;
        Ok(Self { dpi, ring, bitmap })
    }
}

/// État de la boucle du calque : la fenêtre, l'anneau à l'échelle courante, et ce qui a été
/// fait à l'image précédente (affiché ou non, dernière remise au premier plan).
struct OverlayLoop {
    base_ring: Ring,
    // Les ondes sont déclarées avant la fenêtre de l'anneau : celle-ci retire la classe en dernier.
    waves: WaveLayer,
    window: LayeredWindow,
    rendering: ScaledRing,
    is_shown: bool,
    last_raise: Instant,
}

impl OverlayLoop {
    fn new(base_ring: &Ring) -> Result<Self> {
        Ok(Self {
            base_ring: *base_ring,
            waves: WaveLayer::default(),
            window: LayeredWindow::create(base_ring.canvas_size())?,
            rendering: ScaledRing::render(base_ring, STANDARD_DPI)?,
            is_shown: false,
            last_raise: Instant::now(),
        })
    }

    fn run(&mut self, feeds: &Feeds, stop_requested: &AtomicBool) {
        while !stop_requested.load(Ordering::Relaxed) {
            pump_messages();
            if feeds.effects.is_active() {
                self.start_waves(&feeds.clicks);
                self.run_frame();
                self.waves.draw_frame(Instant::now());
                wait_for_next_frame();
            } else {
                // Effets coupés : les clics en attente sont jetés, les ondes en cours disparaissent.
                while feeds.clicks.try_recv().is_ok() {}
                self.waves.clear();
                self.hide();
                thread::sleep(HIDDEN_POLL_DELAY);
            }
        }
    }

    /// Une onde par appui reçu, à l'endroit du clic, à l'échelle de l'écran qui le porte.
    fn start_waves(&mut self, clicks: &Receiver<ClickEvent>) {
        while let Ok(click) = clicks.try_recv() {
            let dpi = monitor_dpi(POINT {
                x: click.x,
                y: click.y,
            });
            self.waves
                .spawn(ClickWave::left_click(click.x, click.y, click.at, dpi));
        }
    }

    /// Place l'anneau sur le curseur, et l'affiche s'il ne l'était pas encore.
    /// Masqué tant que Windows masque le curseur ; repasse au premier plan à intervalle régulier.
    fn run_frame(&mut self) {
        let mut cursor = POINT::default();
        // Échec possible sur un bureau verrouillé : l'image est sautée, la suivante réessaie.
        // SAFETY : `cursor` vit jusqu'au retour de l'appel.
        if unsafe { GetCursorPos(&mut cursor) }.is_err() {
            return;
        }
        if !is_cursor_visible() {
            self.hide();
            return;
        }
        self.rescale_for(monitor_dpi(cursor));
        let bounds = self.rendering.ring.bounds_around(cursor.x, cursor.y);
        if self
            .window
            .present(self.rendering.bitmap.device_context(), bounds)
            .is_err()
        {
            return;
        }
        if !self.is_shown {
            self.window.show();
            self.is_shown = true;
        }
        self.raise_if_due();
    }

    /// Le trait se redessine quand l'échelle de l'écran sous le curseur change.
    fn rescale_for(&mut self, dpi: u32) {
        if dpi == self.rendering.dpi {
            return;
        }
        // Échec de dessin : on garde l'ancienne image, la suivante réessaie.
        if let Ok(new_rendering) = ScaledRing::render(&self.base_ring, dpi) {
            self.rendering = new_rendering;
        }
    }

    fn raise_if_due(&mut self) {
        if self.last_raise.elapsed() >= RAISE_INTERVAL {
            self.window.raise();
            self.waves.raise();
            self.last_raise = Instant::now();
        }
    }

    fn hide(&mut self) {
        if self.is_shown {
            self.window.hide();
            self.is_shown = false;
        }
    }
}

/// Windows masque le curseur (vidéo plein écran, saisie) : l'anneau le suit.
/// En cas d'échec de lecture, on le considère visible plutôt que de faire disparaître l'anneau.
fn is_cursor_visible() -> bool {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` vit jusqu'au retour de l'appel, `cbSize` est renseigné.
    match unsafe { GetCursorInfo(&mut info) } {
        Ok(()) => info.flags.0 & CURSOR_SHOWING.0 != 0,
        Err(_) => true,
    }
}

/// Résolution (en ppp) de l'écran qui contient le point ; 96 si Windows ne la donne pas.
fn monitor_dpi(point: POINT) -> u32 {
    // SAFETY : appel Win32 sans pointeur à garder.
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let (mut dpi_x, mut dpi_y) = (0, 0);
    // SAFETY : `dpi_x` et `dpi_y` vivent jusqu'au retour de l'appel.
    match unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) } {
        Ok(()) if dpi_x > 0 => dpi_x,
        _ => STANDARD_DPI,
    }
}

fn pump_messages() {
    let mut message = MSG::default();
    // SAFETY : `message` vit pendant toute la boucle ; les messages sont ceux de ce fil.
    while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
        // SAFETY : message reçu par ce fil, valide pendant l'appel.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// Cale le dessin sur le rafraîchissement de l'écran : une position lue par image affichée.
fn wait_for_next_frame() {
    // SAFETY : appel Win32 sans paramètre.
    if unsafe { DwmFlush() }.is_err() {
        thread::sleep(FALLBACK_FRAME_DELAY);
    }
}
