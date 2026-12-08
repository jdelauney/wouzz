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
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows::core::Result;

use super::annotation_layer::AnnotationLayer;
use super::effects_look::EffectsLook;
use super::frame_pacing::{pump_messages, wait_for_next_frame};
use super::keys_banner_layer::KeysBannerLayer;
use super::layered_window::LayeredWindow;
use super::ring_bitmap::ScaledRing;
use super::screen::{STANDARD_DPI, cursor_position, monitor_dpi};
use super::spotlight_layer::SpotlightLayer;
use super::wave_layer::WaveLayer;
use crate::features::input::{ClickEvent, KeyEvent, SharedFieldState};
use crate::features::overlay::domain::ring::Ring;
use crate::features::overlay::domain::spotlight::Spotlight;
use crate::features::overlay::{AnnotationsState, Effect, EffectsState};
use crate::features::settings::AppearanceState;

/// Pause entre deux vérifications quand les effets sont coupés.
const HIDDEN_POLL_DELAY: Duration = Duration::from_millis(50);

/// Délai entre deux remises du calque au premier plan.
const RAISE_INTERVAL: Duration = Duration::from_millis(100);

/// Ce que le calque lit à chaque image : l'état des effets (projecteur compris) et celui des
/// annotations, les clics à marquer, les touches à montrer, et l'état du champ qui confirme le texte tapé.
/// Les réglages d'apparence (Réglages) ne sont relus que quand leur numéro de version change.
pub struct Feeds {
    pub effects: EffectsState,
    pub appearance: AppearanceState,
    pub annotations: AnnotationsState,
    pub clicks: Receiver<ClickEvent>,
    pub keys: Receiver<KeyEvent>,
    pub field: SharedFieldState,
    /// Prévenu au relâchement du raccourci quand une touche a changé la forme des annotations : il
    /// la fait garder (sur un autre fil, jamais sur celui du calque).
    pub shape_keeper: Arc<dyn Fn() + Send + Sync>,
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
    /// L'anneau est dessiné d'après `feeds.appearance`, et redessiné quand les Réglages le changent.
    /// Renvoie la raison de l'échec si la fenêtre ou l'image n'ont pas pu être créées.
    pub fn start(feeds: Feeds) -> std::result::Result<Self, String> {
        let stop_requested = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop_requested);
        let (ready_sender, ready_receiver) = mpsc::channel();
        let thread = thread::spawn(move || {
            run(&feeds, &thread_stop, &ready_sender);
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
    feeds: &Feeds,
    stop_requested: &AtomicBool,
    ready: &mpsc::Sender<std::result::Result<(), String>>,
) {
    // Le calque doit connaître les pixels réels de chaque écran, quelle que soit son échelle.
    // SAFETY : réglage du fil courant, sans pointeur.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    match OverlayLoop::new(feeds) {
        Ok(mut overlay) => {
            let _ = ready.send(Ok(()));
            overlay.run(feeds, stop_requested);
        }
        Err(error) => {
            let _ = ready.send(Err(error.to_string()));
        }
    }
}

/// État de la boucle du calque : la fenêtre, l'anneau à l'échelle courante, et ce qui a été
/// fait à l'image précédente (affiché ou non, dernière remise au premier plan).
pub(super) struct OverlayLoop {
    pub(super) base_ring: Ring,
    /// Version des réglages d'apparence dont `base_ring` est tiré.
    pub(super) ring_version: u64,
    /// Les réglages des ondes de clic, relus quand les Réglages changent.
    pub(super) look: EffectsLook,
    // Les autres couches sont déclarées avant la fenêtre de l'anneau : celle-ci retire la
    // classe de fenêtre en dernier.
    pub(super) spotlight: SpotlightLayer,
    pub(super) annotations: AnnotationLayer,
    pub(super) waves: WaveLayer,
    pub(super) keys: KeysBannerLayer,
    pub(super) window: LayeredWindow,
    pub(super) rendering: ScaledRing,
    pub(super) is_shown: bool,
    pub(super) last_raise: Instant,
    /// Remise au premier plan à faire tout de suite (le projecteur vient d'apparaître).
    pub(super) raise_now: bool,
}

impl OverlayLoop {
    fn new(feeds: &Feeds) -> Result<Self> {
        // Le numéro d'abord, les valeurs ensuite : un changement entre les deux est relu à la 1re image.
        let version = feeds.appearance.version();
        let appearance = feeds.appearance.current();
        let base_ring = Ring::from_appearance(&appearance.ring);
        // La fenêtre de l'anneau d'abord : elle enregistre la classe que les autres réutilisent.
        let window = LayeredWindow::create(base_ring.canvas_size())?;
        let mut keys = KeysBannerLayer::create(feeds.field.clone())?;
        keys.apply(appearance.keys);
        Ok(Self {
            base_ring,
            ring_version: version,
            look: EffectsLook::new(version, appearance.clicks),
            spotlight: SpotlightLayer::create(Spotlight::from_appearance(&appearance.spotlight))?,
            annotations: AnnotationLayer::create(
                feeds.annotations.clone(),
                feeds.appearance.clone(),
                {
                    let keeper = feeds.shape_keeper.clone();
                    Box::new(move || keeper())
                },
            )?,
            waves: WaveLayer::default(),
            keys,
            window,
            rendering: ScaledRing::render(&base_ring, STANDARD_DPI)?,
            is_shown: false,
            last_raise: Instant::now(),
            raise_now: false,
        })
    }

    fn run(&mut self, feeds: &Feeds, stop_requested: &AtomicBool) {
        while !stop_requested.load(Ordering::Relaxed) {
            pump_messages();
            if feeds.effects.is_active() {
                self.draw_active_frame(feeds);
                wait_for_next_frame();
            } else {
                self.draw_idle_frame(feeds);
                if self.spotlight.is_idle() {
                    thread::sleep(HIDDEN_POLL_DELAY);
                } else {
                    wait_for_next_frame();
                }
            }
        }
    }

    /// Une image effets actifs : projecteur, annotations, ondes, anneau et bandeau des touches.
    fn draw_active_frame(&mut self, feeds: &Feeds) {
        self.refresh_layers_look(&feeds.appearance);
        self.draw_spotlight(feeds.effects.shows(Effect::Spotlight));
        self.draw_annotations();
        self.start_waves(&feeds.clicks, feeds.effects.shows(Effect::ClickEffects));
        if feeds.effects.shows(Effect::Ring) {
            self.refresh_ring(&feeds.appearance);
            self.run_frame();
        } else {
            // Anneau coupé : il disparaît, le reste du calque garde son rang au premier plan.
            self.hide();
            self.raise_if_due();
        }
        self.waves.draw_frame(Instant::now());
        self.draw_keys(&feeds.keys, feeds.effects.shows(Effect::KeyDisplay));
    }

    /// Une image effets coupés : le calque se vide et l'anneau se cache.
    fn draw_idle_frame(&mut self, feeds: &Feeds) {
        // Effets coupés : les clics et raccourcis en attente sont jetés, les ondes et le bandeau en
        // cours disparaissent.
        while feeds.clicks.try_recv().is_ok() {}
        while feeds.keys.try_recv().is_ok() {}
        // Couper les effets cache aussi le projecteur, en fondu (son interrupteur reste tel
        // quel) : on garde le rythme des images jusqu'à ce que l'écran soit redevenu normal.
        self.draw_spotlight(false);
        // La souris est rendue et les traits sont effacés.
        self.annotations.release();
        self.waves.clear();
        self.keys.clear();
        self.hide();
    }

    /// Fait avancer le fondu du projecteur : tous les écrans assombris sauf le cercle autour du
    /// curseur, ou le retour à l'écran normal. Le cercle reste au dernier endroit connu quand
    /// Windows ne donne pas le curseur (bureau verrouillé) ou le masque.
    fn draw_spotlight(&mut self, is_on: bool) {
        self.raise_now |= self
            .spotlight
            .update(is_on, cursor_position(), Instant::now());
    }

    /// Fait avancer les annotations : maintien de Ctrl + Maj + D relu par l'état des touches, trait
    /// suivi à la souris, fenêtres redessinées seulement si un trait change.
    fn draw_annotations(&mut self) {
        self.raise_now |= self.annotations.update(Instant::now());
    }

    /// Une onde par appui reçu, à l'endroit du clic, à l'échelle de l'écran qui le porte. Effets de
    /// clic coupés : les appuis reçus sont jetés et les ondes en cours disparaissent aussitôt.
    fn start_waves(&mut self, clicks: &Receiver<ClickEvent>, is_shown: bool) {
        if !is_shown {
            while clicks.try_recv().is_ok() {}
            self.waves.clear();
            return;
        }
        while let Ok(click) = clicks.try_recv() {
            let dpi = monitor_dpi(POINT {
                x: click.x,
                y: click.y,
            });
            self.waves.spawn_click(&click, dpi, &self.look.clicks);
        }
    }

    /// Fait passer au bandeau les raccourcis et le texte tapé reçus, puis le dessine sur l'écran du curseur.
    /// Affichage des touches coupé : les touches reçues sont jetées et le bandeau en cours disparaît.
    fn draw_keys(&mut self, keys: &Receiver<KeyEvent>, is_shown: bool) {
        if !is_shown {
            while keys.try_recv().is_ok() {}
            self.keys.clear();
            return;
        }
        while let Ok(event) = keys.try_recv() {
            self.keys.show(event);
        }
        // Sans position de curseur (bureau verrouillé) : image sautée, la suivante réessaie.
        if let Some(cursor) = cursor_position() {
            self.keys.draw_frame(Instant::now(), cursor);
        }
    }

    pub(super) fn raise_if_due(&mut self) {
        if self.raise_now || self.last_raise.elapsed() >= RAISE_INTERVAL {
            // Le projecteur d'abord, puis les annotations : elles restent visibles au-dessus de son
            // voile, et sous l'anneau, les ondes et le bandeau.
            self.spotlight.raise();
            self.annotations.raise();
            self.window.raise();
            self.waves.raise();
            self.keys.raise();
            self.last_raise = Instant::now();
            self.raise_now = false;
        }
    }
}
