// La fenêtre « prompter » (US-036) : le créateur y écrit son texte, puis le lit pendant qu'il défile.
// Son contenu est en React (`src/features/prompter/`) ; ce fichier la crée, la protège de la capture,
// la place là où il l'a laissée, la montre quand son contenu est prêt. Ses commandes sont dans
// `prompter_commands.rs`.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`). Si la protection échoue, elle ne s'ouvre pas et le créateur en est
// prévenu par une notification neutre (la cause exacte va au journal) : mieux vaut pas de prompteur qu'un
// prompteur dans la vidéo.
// Créer une WebView2 bloque le fil qui la crée : l'ouverture part toujours sur un fil à part.
// Le texte du créateur n'est jamais écrit dans un journal.

use std::borrow::Cow;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize,
    WebviewWindow, WindowEvent,
};

use super::prompter_geometry_store::FilePrompterGeometryStore;
use crate::features::camera::domain::bubble_placement::WorkArea;
use crate::features::prompter::domain::prompter_geometry::{GeometryTracker, WindowGeometry};
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::system_context;
use crate::features::recording::infrastructure::window_placement::ensure_protected;
use crate::features::recording::{Notice, Notifier};

pub const PROMPTER_LABEL: &str = "prompter";
/// Événement envoyé à la page quand la fenêtre est fermée par un autre moyen que sa croix (Alt + F4) :
/// la page garde d'abord le texte, puis demande la fermeture.
const EVENT_CLOSE_REQUESTED: &str = "prompter-close-requested";
/// Événement envoyé à la page par le raccourci « lire ou mettre en pause » (la page ignore la vue « Écrire »).
const EVENT_TOGGLE: &str = "prompter-toggle";
/// Événement envoyé à la page par le raccourci « revenir au début ».
const EVENT_RESTART: &str = "prompter-restart";

/// Cadence à laquelle la place est regardée : le geste fini est écrit au plus ~250 ms après sa pause.
const GEOMETRY_POLL: Duration = Duration::from_millis(250);
/// Attente au plus que le prompteur garde son texte et se ferme, quand Wouzz quitte.
const EXIT_WAIT: Duration = Duration::from_secs(3);
const EXIT_POLL: Duration = Duration::from_millis(50);

const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 240.0;
/// Taille d'origine (points logiques), bornée à la zone de travail de l'écran.
const ORIGIN_WIDTH: f64 = 900.0;
const ORIGIN_HEIGHT: f64 = 480.0;
/// Marge gardée autour de la fenêtre d'origine sur un petit écran (points logiques).
const SCREEN_MARGIN: f64 = 32.0;

const PROMPTER_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(PROMPTER_LABEL),
    width: ORIGIN_WIDTH,
    height: ORIGIN_HEIGHT,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Taille d'origine réduite pour tenir dans la zone de travail (points logiques).
fn fitted_origin(work_width: f64, work_height: f64) -> (f64, f64) {
    (
        ORIGIN_WIDTH.min(work_width - SCREEN_MARGIN),
        ORIGIN_HEIGHT.min(work_height - SCREEN_MARGIN),
    )
}

fn work_area_of(monitor: &Monitor) -> WorkArea {
    let area = monitor.work_area();
    WorkArea {
        left: area.position.x,
        top: area.position.y,
        width: area.size.width,
        height: area.size.height,
    }
}

/// Adaptateur Tauri du prompteur. Une copie est gérée par Tauri : le panneau l'ouvre.
#[derive(Clone)]
pub struct PrompterWindow {
    controls: ControlWindows,
    notifier: Arc<dyn Notifier>,
    /// Une seule création à la fois : deux clics rapides ne font pas deux fenêtres.
    creating: Arc<Mutex<()>>,
    geometry: Arc<Mutex<GeometryTracker>>,
    geometry_store: Arc<FilePrompterGeometryStore>,
    /// Prise pendant « décider quoi écrire puis écrire » : la sortie de Wouzz attend une écriture déjà partie.
    geometry_writing: Arc<Mutex<()>>,
}

impl PrompterWindow {
    pub fn new(controls: ControlWindows, notifier: Arc<dyn Notifier>) -> Self {
        Self {
            controls,
            notifier,
            creating: Arc::new(Mutex::new(())),
            geometry: Arc::new(Mutex::new(GeometryTracker::default())),
            geometry_store: Arc::new(FilePrompterGeometryStore::in_app_data()),
            geometry_writing: Arc::new(Mutex::new(())),
        }
    }

    /// Ouvre le prompteur, ou ramène devant celui qui est déjà ouvert. Rend la main aussitôt.
    pub fn open(&self) {
        let this = self.clone();
        thread::spawn(move || this.open_now());
    }

    fn open_now(&self) {
        let _creation = self.creating.lock().unwrap_or_else(PoisonError::into_inner);
        let opened = match self.controls.app.get_webview_window(PROMPTER_LABEL) {
            Some(window) => bring_to_front(&window),
            None => self.create_and_show(),
        };
        if let Err(reason) = opened {
            log_failure(&reason);
            self.notifier.notify(Notice::PrompterUnavailable);
        }
    }

    fn create_and_show(&self) -> Result<(), String> {
        let monitor = system_context::screen_under_cursor()
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour le prompteur")?;
        let scale = monitor.scale_factor();
        let work = work_area_of(&monitor);
        let (width, height) = fitted_origin(
            f64::from(work.width) / scale,
            f64::from(work.height) / scale,
        );
        let spec = WindowSpec {
            width,
            height,
            ..PROMPTER_WINDOW
        };
        let window = self.controls.open_hidden(&spec, &monitor)?;
        if let Err(reason) = self.make_resizable(&window) {
            let _ = window.destroy();
            return Err(reason);
        }
        self.restore_geometry(&window);
        self.controls.show_when_ready(&window, PROMPTER_LABEL)?;
        // Le prompteur est déjà montré : un focus refusé ne justifie pas une alerte au créateur.
        let _ = window.set_focus();
        Ok(())
    }

    /// Les fenêtres de contrôle ont une taille fixe ; le prompteur, lui, se redimensionne. Alt + F4 ne
    /// le ferme pas : la page garde d'abord le texte. Sa place est suivie pour la rouvrir au même endroit.
    fn make_resizable(&self, window: &WebviewWindow) -> Result<(), String> {
        window
            .set_resizable(true)
            .map_err(|error| error.to_string())?;
        window
            .set_min_size(Some(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT)))
            .map_err(|error| error.to_string())?;
        let this = self.clone();
        self.watch_geometry();
        window.on_window_event(move |event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = this
                    .controls
                    .app
                    .emit_to(PROMPTER_LABEL, EVENT_CLOSE_REQUESTED, ());
            }
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => this.track_geometry(),
            WindowEvent::Destroyed => this.keep_geometry_in_background(),
            _ => {}
        });
        Ok(())
    }

    /// Reprend la place gardée si elle tombe encore sur un écran ; sinon la fenêtre reste au centre.
    fn restore_geometry(&self, window: &WebviewWindow) {
        let Some(saved) = self
            .geometry_store
            .load()
            .and_then(|saved| self.restored(saved))
        else {
            return;
        };
        let position = PhysicalPosition::new(saved.x, saved.y);
        // Position avant et après la taille : un écran d'une autre échelle peut la changer.
        let placed = window
            .set_position(position)
            .and_then(|()| window.set_size(PhysicalSize::new(saved.width, saved.height)))
            .and_then(|()| window.set_position(position));
        match placed {
            // La place reprise est déjà gardée : le geste de reprise ne la réécrit pas.
            Ok(()) => self
                .geometry
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .seed(saved),
            Err(error) => log_failure(&format!("place gardée non reprise : {error}")),
        }
    }

    /// La place gardée, ramenée dans l'écran qui la porte ; la taille minimale suit l'échelle de CET
    /// écran (pas celle du curseur). `None` si aucun écran ne porte plus la fenêtre.
    fn restored(&self, saved: WindowGeometry) -> Option<WindowGeometry> {
        let monitors = self.controls.app.available_monitors().unwrap_or_default();
        monitors.iter().find_map(|monitor| {
            let scale = monitor.scale_factor();
            let min = (
                (MIN_WIDTH * scale).round() as u32,
                (MIN_HEIGHT * scale).round() as u32,
            );
            saved.restored(&[work_area_of(monitor)], min)
        })
    }

    /// Note la place actuelle (jamais celle du plein écran ni d'une fenêtre réduite).
    pub(super) fn track_geometry(&self) {
        let Some(window) = self.controls.app.get_webview_window(PROMPTER_LABEL) else {
            return;
        };
        if window.is_minimized().unwrap_or(true) {
            return;
        }
        let is_fullscreen = window.is_fullscreen().unwrap_or(false);
        if let (Ok(position), Ok(size)) = (window.outer_position(), window.inner_size()) {
            let geometry = WindowGeometry {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
            };
            self.geometry
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .note(geometry, is_fullscreen, Instant::now());
        }
    }

    /// Écrit la place si elle a changé depuis la dernière écriture, tout de suite (disque lent : à appeler
    /// hors du fil principal, ou à la sortie de Wouzz où l'on doit attendre).
    pub fn keep_geometry_now(&self) {
        // Fenêtre encore ouverte : sa place du moment (le dernier geste peut ne pas être arrivé).
        self.track_geometry();
        let _writing = self.lock_geometry_writing();
        let unwritten = self
            .geometry
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take_unwritten();
        self.write_geometry(unwritten);
    }

    fn lock_geometry_writing(&self) -> std::sync::MutexGuard<'_, ()> {
        self.geometry_writing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn write_geometry(&self, geometry: Option<WindowGeometry>) {
        if let Some(geometry) = geometry
            && let Err(error) = self.geometry_store.save(&geometry)
        {
            log_failure(&format!("place non gardée : {error}"));
        }
    }

    /// À la fermeture de la fenêtre : écriture sur un fil à part.
    fn keep_geometry_in_background(&self) {
        let this = self.clone();
        thread::spawn(move || this.keep_geometry_now());
    }

    /// Pendant que la fenêtre existe : une écriture par geste fini (déplacement, redimensionnement), sur un
    /// fil à part, sans rien écrire si la place n'a pas changé. Ainsi un arrêt brutal ne perd que le geste en cours.
    fn watch_geometry(&self) {
        let this = self.clone();
        thread::spawn(move || {
            while this
                .controls
                .app
                .get_webview_window(PROMPTER_LABEL)
                .is_some()
            {
                thread::sleep(GEOMETRY_POLL);
                let _writing = this.lock_geometry_writing();
                let due = this
                    .geometry
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .take_due(Instant::now());
                this.write_geometry(due);
            }
        });
    }

    /// « Quitter Wouzz » : demande au prompteur ouvert de garder son texte et de se fermer (la page le fait
    /// avant de demander sa destruction ; sa place est alors écrite à la fermeture), et attend au plus
    /// `EXIT_WAIT`. Si le texte ne peut pas être gardé, la page garde la fenêtre ouverte : on quitte quand
    /// même, la place seule est écrite. Appelé hors du fil principal.
    pub fn close_for_exit(&self) {
        let app = &self.controls.app;
        if app.get_webview_window(PROMPTER_LABEL).is_none() {
            return;
        }
        let _ = app.emit_to(PROMPTER_LABEL, EVENT_CLOSE_REQUESTED, ());
        let deadline = Instant::now() + EXIT_WAIT;
        while app.get_webview_window(PROMPTER_LABEL).is_some() && Instant::now() < deadline {
            thread::sleep(EXIT_POLL);
        }
        self.keep_geometry_now();
    }

    /// Plein écran ou retour à la taille d'avant ; rend le nouvel état. La protection de la capture est
    /// reposée et relue après le changement : si elle ne tient plus, on revient en arrière.
    pub(super) fn toggle_fullscreen(&self, window: &WebviewWindow) -> Result<bool, String> {
        let entering = !window.is_fullscreen().map_err(|error| error.to_string())?;
        if entering {
            self.track_geometry();
        }
        window
            .set_fullscreen(entering)
            .map_err(|error| error.to_string())?;
        if let Err(reason) = ensure_protected(window) {
            // Retour à la taille d'avant, puis nouvelle vérification : jamais visible sans protection.
            let _ = window.set_fullscreen(!entering);
            if let Err(again) = ensure_protected(window) {
                let _ = window.hide();
                log_failure(&format!("fenêtre cachée, protection perdue : {again}"));
                self.notifier.notify(Notice::PrompterUnavailable);
            }
            return Err(reason);
        }
        Ok(entering)
    }
}

fn bring_to_front(window: &WebviewWindow) -> Result<(), String> {
    window.unminimize().map_err(|error| error.to_string())?;
    window.show().map_err(|error| error.to_string())?;
    // Déjà montré : un focus refusé ne justifie pas une alerte.
    let _ = window.set_focus();
    Ok(())
}

/// Raccourci global « lire ou mettre en pause » : prévient la page du prompteur, sans la montrer ni lui donner
/// le focus (le créateur lit pendant qu'il enregistre dans une autre application). Prompteur fermé : rien.
pub fn toggle_prompter_playback(app: &AppHandle) {
    tell_prompter(app, EVENT_TOGGLE);
}

/// Raccourci global « revenir au début » : même chemin, la page remet la lecture au premier mot.
pub fn restart_prompter_playback(app: &AppHandle) {
    tell_prompter(app, EVENT_RESTART);
}

fn tell_prompter(app: &AppHandle, event: &str) {
    if app.get_webview_window(PROMPTER_LABEL).is_some() {
        let _ = app.emit_to(PROMPTER_LABEL, event, ());
    }
}

/// Seule la raison technique va au journal ; le créateur reçoit une notification.
pub(super) fn log_failure(reason: &str) {
    eprintln!("prompteur : {reason}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_screen_keeps_the_origin_size() {
        assert_eq!(fitted_origin(1920.0, 1000.0), (900.0, 480.0));
    }

    #[test]
    fn small_screen_shrinks_the_window_and_keeps_the_margin() {
        assert_eq!(fitted_origin(800.0, 400.0), (768.0, 368.0));
    }
}
