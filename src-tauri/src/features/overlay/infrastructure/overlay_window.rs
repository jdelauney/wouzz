// Calque d'effets Windows : une petite fenêtre Win32 transparente, toujours au-dessus, qui laisse
// passer clics et saisie, dessinée en Direct2D et déplacée sur le curseur à chaque image.
// Hors WebView, pour rester fluide et laisser passer les clics de façon fiable.
// La fenêtre est dans `layered_window`, l'image de l'anneau dans `ring_bitmap`, les ondes de clic
// dans `wave_layer`, le bandeau des touches dans `keys_banner_layer` ; ici, le fil et la boucle qui
// suivent le curseur, lancent les ondes et montrent les raccourcis.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
};
use windows::core::Result;

use super::keys_banner_layer::KeysBannerLayer;
use super::layered_window::LayeredWindow;
use super::ring_bitmap::RingBitmap;
use super::screen::{STANDARD_DPI, cursor_position, is_cursor_visible, monitor_dpi};
use super::spotlight_layer::SpotlightLayer;
use super::wave_layer::WaveLayer;
use crate::features::input::{ClickEvent, KeyEvent, SharedFieldState};
use crate::features::overlay::domain::ring::Ring;
use crate::features::overlay::domain::spotlight::Spotlight;
use crate::features::overlay::{EffectsState, SpotlightState};

/// Attente quand le compositeur de Windows ne donne pas le rythme (DwmFlush en échec).
const FALLBACK_FRAME_DELAY: Duration = Duration::from_millis(16);
/// Pause entre deux vérifications quand les effets sont coupés.
const HIDDEN_POLL_DELAY: Duration = Duration::from_millis(50);
/// Délai entre deux remises du calque au premier plan.
const RAISE_INTERVAL: Duration = Duration::from_millis(100);

/// Ce que le calque lit à chaque image : l'état des effets, celui du projecteur, les clics à
/// marquer, les touches à montrer, et l'état du champ qui confirme le texte tapé.
pub struct Feeds {
    pub effects: EffectsState,
    pub spotlight: SpotlightState,
    pub clicks: Receiver<ClickEvent>,
    pub keys: Receiver<KeyEvent>,
    pub field: SharedFieldState,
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
    /// `feeds.clicks` apporte les appuis du bouton gauche ou droit, qui donnent chacun une onde ;
    /// `feeds.keys` apporte les raccourcis et le texte tapé à montrer dans le bandeau.
    /// Renvoie la raison de l'échec si la fenêtre ou l'image n'ont pas pu être créées.
    pub fn start(ring: Ring, feeds: Feeds) -> std::result::Result<Self, String> {
        let stop_requested = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop_requested);
        let (ready_sender, ready_receiver) = mpsc::channel();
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
    match OverlayLoop::new(ring, feeds.field.clone()) {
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
    // Les ondes et le bandeau sont déclarés avant la fenêtre de l'anneau : celle-ci retire la
    // classe de fenêtre en dernier.
    spotlight: SpotlightLayer,
    waves: WaveLayer,
    keys: KeysBannerLayer,
    window: LayeredWindow,
    rendering: ScaledRing,
    is_shown: bool,
    last_raise: Instant,
    /// Remise au premier plan à faire tout de suite (le projecteur vient d'apparaître).
    raise_now: bool,
}

impl OverlayLoop {
    fn new(base_ring: &Ring, field: SharedFieldState) -> Result<Self> {
        // La fenêtre de l'anneau d'abord : elle enregistre la classe que les autres réutilisent.
        let window = LayeredWindow::create(base_ring.canvas_size())?;
        Ok(Self {
            base_ring: *base_ring,
            spotlight: SpotlightLayer::create(Spotlight::default())?,
            waves: WaveLayer::default(),
            keys: KeysBannerLayer::create(field)?,
            window,
            rendering: ScaledRing::render(base_ring, STANDARD_DPI)?,
            is_shown: false,
            last_raise: Instant::now(),
            raise_now: false,
        })
    }

    fn run(&mut self, feeds: &Feeds, stop_requested: &AtomicBool) {
        while !stop_requested.load(Ordering::Relaxed) {
            pump_messages();
            if feeds.effects.is_active() {
                self.draw_spotlight(feeds.spotlight.is_on());
                self.start_waves(&feeds.clicks);
                self.run_frame();
                self.waves.draw_frame(Instant::now());
                self.draw_keys(&feeds.keys);
                wait_for_next_frame();
            } else {
                // Effets coupés : les clics et raccourcis en attente sont jetés, les ondes et le
                // bandeau en cours disparaissent.
                while feeds.clicks.try_recv().is_ok() {}
                while feeds.keys.try_recv().is_ok() {}
                // Couper les effets éteint aussi le projecteur, en fondu : on garde le rythme
                // des images jusqu'à ce que l'écran soit redevenu normal.
                feeds.spotlight.turn_off();
                self.draw_spotlight(false);
                self.waves.clear();
                self.keys.clear();
                self.hide();
                if self.spotlight.is_idle() {
                    thread::sleep(HIDDEN_POLL_DELAY);
                } else {
                    wait_for_next_frame();
                }
            }
        }
    }

    /// Fait avancer le fondu du projecteur : tous les écrans assombris sauf le cercle autour du
    /// curseur, ou le retour à l'écran normal. Le cercle reste au dernier endroit connu quand
    /// Windows ne donne pas le curseur (bureau verrouillé) ou le masque.
    fn draw_spotlight(&mut self, is_on: bool) {
        self.raise_now |= self
            .spotlight
            .update(is_on, cursor_position(), Instant::now());
    }

    /// Une onde par appui reçu, à l'endroit du clic, à l'échelle de l'écran qui le porte.
    fn start_waves(&mut self, clicks: &Receiver<ClickEvent>) {
        while let Ok(click) = clicks.try_recv() {
            let dpi = monitor_dpi(POINT {
                x: click.x,
                y: click.y,
            });
            self.waves.spawn_click(&click, dpi);
        }
    }

    /// Fait passer au bandeau les raccourcis et le texte tapé reçus, puis le dessine sur l'écran du curseur.
    fn draw_keys(&mut self, keys: &Receiver<KeyEvent>) {
        while let Ok(event) = keys.try_recv() {
            self.keys.show(event);
        }
        // Sans position de curseur (bureau verrouillé) : image sautée, la suivante réessaie.
        if let Some(cursor) = cursor_position() {
            self.keys.draw_frame(Instant::now(), cursor);
        }
    }

    /// Place l'anneau sur le curseur, et l'affiche s'il ne l'était pas encore.
    /// Masqué tant que Windows masque le curseur ; repasse au premier plan à intervalle régulier.
    fn run_frame(&mut self) {
        // Échec possible sur un bureau verrouillé : l'image est sautée, la suivante réessaie.
        let Some(cursor) = cursor_position() else {
            return;
        };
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
        if self.raise_now || self.last_raise.elapsed() >= RAISE_INTERVAL {
            // Le projecteur d'abord : il reste sous l'anneau, les ondes et le bandeau.
            self.spotlight.raise();
            self.window.raise();
            self.waves.raise();
            self.keys.raise();
            self.last_raise = Instant::now();
            self.raise_now = false;
        }
    }

    fn hide(&mut self) {
        if self.is_shown {
            self.window.hide();
            self.is_shown = false;
        }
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
