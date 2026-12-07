// Fenêtres de contrôle d'un enregistrement : le compte à rebours « 3, 2, 1 » au centre de l'écran
// enregistré, puis la barre d'enregistrement en haut au centre. Leur contenu est en React
// (`src/app/recording-bar/`) ; ce fichier les crée, les protège de la capture et les place.
//
// Règle du projet : une fenêtre de contrôle est protégée AVANT d'être montrée : créée cachée,
// protégée, puis montrée. Si la protection échoue, elle reste fermée : mieux vaut une barre absente
// (le menu de l'icône arrête) qu'une barre dans la vidéo. Le calque d'effets n'est jamais protégé.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

use super::capture_protection::capture_protection_enabled;
use crate::features::recording::{RecordingControls, ScreenTarget};

const COUNTDOWN_LABEL: &str = "countdown";
const BAR_LABEL: &str = "recording-bar";
/// Événement envoyé à la barre quand la capture tourne ; sa charge est l'instant de départ
/// (millisecondes depuis 1970), d'où elle calcule le chrono.
pub const EVENT_RECORDING_STARTED: &str = "recording-started";
/// Événement envoyé à la barre quand la vidéo gagne ou perd la voix ; sa charge est vraie si elle l'a.
pub const EVENT_VOICE_STATE: &str = "voice-state";
/// Événement envoyé à la barre quand la vidéo porte le son du PC ; sa charge est vraie si elle le porte.
pub const EVENT_SYSTEM_SOUND_STATE: &str = "system-sound-state";
/// Événement envoyé à la barre quand l'enregistrement passe en pause ou reprend (`PauseState`).
pub const EVENT_PAUSE_STATE: &str = "pause-state";

/// Où en est la pause, pour la barre : le chrono se fige ou repart de la durée enregistrée.
#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PauseState {
    is_paused: bool,
    recorded_milliseconds: u64,
}

const COUNTDOWN_DURATION: Duration = Duration::from_secs(3);
/// Temps laissé à une fenêtre pour charger son contenu avant qu'on s'en passe.
const READY_TIMEOUT: Duration = Duration::from_secs(3);

/// Où se pose une fenêtre sur l'écran enregistré.
#[derive(Clone, Copy)]
pub(crate) enum Anchor {
    Center,
    TopCenter,
}

/// Une fenêtre de contrôle : taille logique (points) et comportement.
pub(crate) struct WindowSpec {
    pub(crate) label: Cow<'static, str>,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) anchor: Anchor,
    /// Le compte à rebours laisse passer les clics et ne prend pas le focus ; la barre, elle,
    /// reçoit la souris et le clavier (déplacement, bouton « Arrêter »).
    pub(crate) is_interactive: bool,
}

// Tailles : pilule de 44 px de haut (maquette), compte à rebours de 128 px ; le reste est de la marge.
const COUNTDOWN_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(COUNTDOWN_LABEL),
    width: 224.0,
    height: 224.0,
    anchor: Anchor::Center,
    is_interactive: false,
};
const BAR_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(BAR_LABEL),
    width: 320.0,
    height: 128.0,
    anchor: Anchor::TopCenter,
    is_interactive: true,
};

/// Les fenêtres qui ont fini de charger leur contenu (elles préviennent par `window_ready`).
#[derive(Default)]
struct ReadySignals {
    ready: Mutex<HashSet<String>>,
    changed: Condvar,
}

impl ReadySignals {
    fn reset(&self, label: &str) {
        if let Ok(mut ready) = self.ready.lock() {
            ready.remove(label);
        }
    }

    fn mark(&self, label: &str) {
        if let Ok(mut ready) = self.ready.lock() {
            ready.insert(label.to_string());
            self.changed.notify_all();
        }
    }

    /// Attend que la fenêtre soit prête ; `false` si elle ne l'est pas après `timeout`.
    fn wait(&self, label: &str, timeout: Duration) -> bool {
        let Ok(ready) = self.ready.lock() else {
            return false;
        };
        self.changed
            .wait_timeout_while(ready, timeout, |ready| !ready.contains(label))
            .is_ok_and(|(_, result)| !result.timed_out())
    }
}

/// Adaptateur Tauri de `RecordingControls`.
#[derive(Clone)]
pub struct ControlWindows {
    pub(crate) app: AppHandle,
    signals: Arc<ReadySignals>,
}

impl ControlWindows {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            signals: Arc::new(ReadySignals::default()),
        }
    }

    /// Crée la fenêtre cachée, la protège de la capture, la place sur l'écran : elle charge son
    /// contenu sans que personne (ni la vidéo) ne la voie.
    pub(crate) fn open_hidden(
        &self,
        spec: &WindowSpec,
        monitor: &Monitor,
    ) -> Result<WebviewWindow, String> {
        let label = &*spec.label;
        self.signals.reset(label);
        let window =
            WebviewWindowBuilder::new(&self.app, label, WebviewUrl::App("index.html".into()))
                .title("Wouzz")
                .inner_size(spec.width, spec.height)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .focused(false)
                .focusable(spec.is_interactive)
                .content_protected(capture_protection_enabled())
                .visible(false)
                .build()
                .map_err(|error| format!("création de la fenêtre « {} » : {error}", spec.label))?;
        let prepared = protect_and_place(&window, spec, monitor);
        if let Err(reason) = prepared {
            let _ = window.destroy();
            return Err(format!("fenêtre « {} » : {reason}", spec.label));
        }
        Ok(window)
    }

    /// Montre la fenêtre une fois son contenu chargé.
    pub(super) fn show_when_ready(
        &self,
        window: &WebviewWindow,
        label: &str,
    ) -> Result<(), String> {
        if !self.signals.wait(label, READY_TIMEOUT) {
            let _ = window.destroy();
            return Err(format!("fenêtre « {label} » : contenu non chargé à temps"));
        }
        window
            .show()
            .map_err(|error| format!("fenêtre « {label} » : {error}"))
    }

    fn show_countdown(&self, monitor: &Monitor) -> Result<(), String> {
        let window = self.open_hidden(&COUNTDOWN_WINDOW, monitor)?;
        self.show_when_ready(&window, COUNTDOWN_LABEL)
    }

    /// Le « 3, 2, 1 » du démarrage et de la reprise : même fenêtre, même durée.
    fn count_down(&self, monitor: &Monitor) {
        match self.show_countdown(monitor) {
            Ok(()) => thread::sleep(COUNTDOWN_DURATION),
            // Sans compte à rebours visible, on ne fait pas attendre le créateur pour rien.
            Err(reason) => log_failure(&reason),
        }
        self.destroy(COUNTDOWN_LABEL);
    }

    fn destroy(&self, label: &str) {
        if let Some(window) = self.app.get_webview_window(label) {
            let _ = window.destroy();
        }
    }

    /// L'écran choisi au démarrage (le même que la capture), sinon l'écran principal.
    pub(super) fn target_monitor(&self, screen: ScreenTarget) -> Option<Monitor> {
        let chosen = self.app.available_monitors().ok().and_then(|monitors| {
            monitors.into_iter().find(|monitor| {
                monitor.position() == &PhysicalPosition::new(screen.left, screen.top)
                    && monitor.size() == &PhysicalSize::new(screen.width, screen.height)
            })
        });
        chosen.or_else(|| self.app.primary_monitor().ok().flatten())
    }

    fn show_bar_now(&self) -> Result<(), String> {
        let window = self
            .app
            .get_webview_window(BAR_LABEL)
            .ok_or("barre d'enregistrement absente")?;
        self.show_when_ready(&window, BAR_LABEL)?;
        // La barre a déjà son écouteur (elle prévient `window_ready` après l'avoir posé).
        self.app
            .emit_to(BAR_LABEL, EVENT_RECORDING_STARTED, epoch_millis())
            .map_err(|error| format!("chrono de la barre : {error}"))
    }
}

impl RecordingControls for ControlWindows {
    fn run_countdown(&self, screen: ScreenTarget) {
        let Some(monitor) = self.target_monitor(screen) else {
            log_failure("aucun écran trouvé pour les fenêtres de contrôle");
            return;
        };
        // La barre charge pendant le compte à rebours, cachée : elle apparaît sans délai ensuite.
        if let Err(reason) = self.open_hidden(&BAR_WINDOW, &monitor) {
            log_failure(&reason);
        }
        self.count_down(&monitor);
    }

    fn run_resume_countdown(&self, screen: ScreenTarget) {
        match self.target_monitor(screen) {
            Some(monitor) => self.count_down(&monitor),
            None => log_failure("aucun écran trouvé pour le compte à rebours de reprise"),
        }
    }

    fn show_bar(&self) {
        if let Err(reason) = self.show_bar_now() {
            log_failure(&reason);
            self.destroy(BAR_LABEL);
        }
    }

    fn close_windows(&self) {
        self.destroy(COUNTDOWN_LABEL);
        self.destroy(BAR_LABEL);
    }

    fn set_voice(&self, has_voice: bool) {
        // Barre déjà fermée (arrêt en cours) : il n'y a plus d'icône à mettre à jour.
        let _ = self.app.emit_to(BAR_LABEL, EVENT_VOICE_STATE, has_voice);
    }

    fn set_system_sound(&self, is_recorded: bool) {
        let _ = self
            .app
            .emit_to(BAR_LABEL, EVENT_SYSTEM_SOUND_STATE, is_recorded);
    }

    fn set_pause(&self, is_paused: bool, recorded: Duration) {
        let state = PauseState {
            is_paused,
            recorded_milliseconds: recorded.as_millis() as u64,
        };
        let _ = self.app.emit_to(BAR_LABEL, EVENT_PAUSE_STATE, state);
    }
}

/// Appelée par une fenêtre de contrôle quand son contenu est chargé et ses écouteurs posés.
/// Le nom de la fenêtre vient de Tauri, jamais de ce que la page envoie.
#[tauri::command]
pub fn window_ready(window: tauri::Window, controls: tauri::State<'_, ControlWindows>) {
    controls.signals.mark(window.label());
}

/// Protège la fenêtre de la capture, règle son comportement et la pose sur l'écran.
fn protect_and_place(
    window: &WebviewWindow,
    spec: &WindowSpec,
    monitor: &Monitor,
) -> Result<(), String> {
    window
        .set_content_protected(capture_protection_enabled())
        .map_err(|error| format!("protection de la capture refusée : {error}"))?;
    if !spec.is_interactive {
        window
            .set_ignore_cursor_events(true)
            .map_err(|error| error.to_string())?;
    }
    place(window, spec, monitor).map_err(|error| error.to_string())
}

/// Pose la fenêtre en pixels physiques : centrée sur la zone de travail (hors barre des tâches) ou en
/// haut de l'écran. Position avant et après la taille : un écran d'une autre échelle peut la changer.
fn place(window: &WebviewWindow, spec: &WindowSpec, monitor: &Monitor) -> tauri::Result<()> {
    let scale = monitor.scale_factor();
    let size = PhysicalSize::new(
        (spec.width * scale).round() as u32,
        (spec.height * scale).round() as u32,
    );
    let position = anchored_position(spec.anchor, monitor, size);
    window.set_position(position)?;
    window.set_size(size)?;
    window.set_position(position)
}

fn anchored_position(
    anchor: Anchor,
    monitor: &Monitor,
    size: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let (origin, area) = match anchor {
        Anchor::Center => (monitor.work_area().position, monitor.work_area().size),
        Anchor::TopCenter => (*monitor.position(), *monitor.size()),
    };
    let x = origin.x + (area.width as i32 - size.width as i32) / 2;
    let y = match anchor {
        Anchor::Center => origin.y + (area.height as i32 - size.height as i32) / 2,
        Anchor::TopCenter => origin.y,
    };
    PhysicalPosition::new(x, y)
}

/// Millisecondes depuis 1970 ; 0 si l'horloge est avant 1970 (le chrono repartira de zéro).
fn epoch_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// Seule la raison technique va au journal ; le créateur garde le menu de l'icône pour arrêter.
fn log_failure(reason: &str) {
    eprintln!("fenêtres de contrôle de l'enregistrement : {reason}");
}
