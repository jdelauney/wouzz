// La fenêtre « panel » : le panneau qui s'ouvre au clic gauche sur l'icône, au-dessus d'elle. Son
// contenu est en React (`src/features/panel/`) ; ce fichier la crée, la protège de la capture, la
// place d'après le rectangle de l'icône et la ferme (perte du focus, Échap, second clic).
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`). Si elle ne peut l'être, elle n'existe pas : le clic gauche ne
// fait rien et le clic droit (menu de secours) reste disponible.
// Elle est créée cachée au lancement, pour s'ouvrir aussitôt ; elle se recrée au clic si elle manque.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, State, WebviewWindow, WindowEvent};

use super::panel_placement::PixelRect;
use super::place_above;
use crate::features::recording::ScreenTarget;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::screen_watch::ScreenWatch;
use crate::features::settings::SettingsService;

pub const PANEL_LABEL: &str = "panel";

/// Taille du panneau en points (taille logique), agrandie selon l'échelle de l'écran à l'ouverture.
/// La hauteur de départ : ensuite, la page donne la hauteur de son contenu.
pub(super) const PANEL_WIDTH: f64 = 320.0;
const PANEL_HEIGHT: f64 = 520.0;
/// Bornes de la hauteur demandée par la page, en points.
const MIN_HEIGHT: f64 = 200.0;
const MAX_HEIGHT: f64 = 900.0;

const PANEL_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(PANEL_LABEL),
    width: PANEL_WIDTH,
    height: PANEL_HEIGHT,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Un clic sur l'icône fait d'abord perdre le focus au panneau, qui se cache : le clic qui suit de
/// moins de ce délai est celui qui l'a fermé, il ne doit pas le rouvrir aussitôt.
const REOPEN_DELAY: Duration = Duration::from_millis(300);

/// Où le panneau est posé (la dernière icône) et sur quelle hauteur, en points.
#[derive(Clone, Copy)]
struct Placement {
    icon: Option<PixelRect>,
    height: f64,
}

/// Adaptateur Tauri du panneau. Une copie est gérée par Tauri : le clic sur l'icône et les
/// commandes de la fenêtre la retrouvent.
#[derive(Clone)]
pub struct PanelWindow {
    controls: ControlWindows,
    /// Le dernier instant où le panneau s'est caché ; sert au délai de réouverture.
    hidden_at: Arc<Mutex<Option<Instant>>>,
    /// Une seule création à la fois : deux clics rapides ne font pas deux fenêtres.
    creating: Arc<Mutex<()>>,
    /// Vrai tant qu'un clic est en traitement : un clic de plus est ignoré.
    is_opening: Arc<AtomicBool>,
    /// L'écran de travail au moment de l'ouverture : le curseur est ensuite sur le panneau ou la
    /// barre des tâches, qui ne disent rien de l'écran à enregistrer.
    opened_screen: Arc<Mutex<Option<ScreenTarget>>>,
    /// L'icône et la hauteur du contenu : le panneau s'y replace quand la page change de taille.
    placement: Arc<Mutex<Placement>>,
}

impl PanelWindow {
    pub fn new(controls: ControlWindows) -> Self {
        Self {
            controls,
            hidden_at: Arc::new(Mutex::new(None)),
            creating: Arc::new(Mutex::new(())),
            is_opening: Arc::new(AtomicBool::new(false)),
            opened_screen: Arc::new(Mutex::new(None)),
            placement: Arc::new(Mutex::new(Placement {
                icon: None,
                height: PANEL_HEIGHT,
            })),
        }
    }

    /// L'écran retenu à la dernière ouverture ; `None` : le démarrage se rabat sur le curseur.
    pub fn opened_screen(&self) -> Option<ScreenTarget> {
        *self
            .opened_screen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn remember_opened_screen(&self) {
        let screen = self
            .controls
            .app
            .try_state::<ScreenWatch>()
            .and_then(|watch| watch.working_screen());
        *self
            .opened_screen
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = screen;
    }

    fn placement(&self) -> Placement {
        *self
            .placement
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn update_placement(&self, change: impl FnOnce(&mut Placement)) {
        let mut placement = self
            .placement
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        change(&mut placement);
    }

    /// Crée le panneau caché, sur un fil à part : créer une WebView2 bloque le fil qui la crée.
    pub fn preload(&self) {
        let this = self.clone();
        thread::spawn(move || {
            this.window();
        });
    }

    /// Clic gauche sur l'icône (relâché) : montre le panneau au-dessus d'elle, ou le cache s'il est ouvert.
    pub fn on_icon_click(&self, icon: PixelRect) {
        if self.is_opening.swap(true, Ordering::AcqRel) {
            return;
        }
        let this = self.clone();
        thread::spawn(move || {
            this.toggle(icon);
            this.is_opening.store(false, Ordering::Release);
        });
    }

    fn toggle(&self, icon: PixelRect) {
        let Some(window) = self.window() else {
            return;
        };
        if window.is_visible().unwrap_or(false) {
            self.hide(&window);
        } else if !self.was_hidden_just_now() {
            self.remember_opened_screen();
            // L'état est à jour avant que le panneau n'apparaisse.
            super::panel_state::publish(&self.controls.app);
            // Jauge et liste des micros : sur un fil à part, tant que le panneau reste ouvert.
            super::panel_state::start_microphone_watch(&self.controls.app);
            if let Err(reason) = self.show_above(&window, icon) {
                log_failure(&reason);
            }
        }
    }

    /// Cache le panneau et retient l'instant, pour ne pas le rouvrir avec le clic qui suit.
    pub fn hide(&self, window: &WebviewWindow) {
        *self
            .hidden_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        let _ = window.hide();
        // Panneau caché : plus de jauge ni de relecture (le micro se ferme seul, sans attente ici).
        super::panel_state::stop_microphone_watch(&self.controls.app);
    }

    fn was_hidden_just_now(&self) -> bool {
        self.hidden_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some_and(|instant| instant.elapsed() < REOPEN_DELAY)
    }

    /// Le panneau existant, ou un neuf (caché, protégé, chargé) ; `None` s'il n'a pas pu s'ouvrir.
    fn window(&self) -> Option<WebviewWindow> {
        let _creation = self.creating.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(window) = self.controls.app.get_webview_window(PANEL_LABEL) {
            return Some(window);
        }
        self.create().inspect_err(|reason| log_failure(reason)).ok()
    }

    fn create(&self) -> Result<WebviewWindow, String> {
        let monitor = self
            .controls
            .app
            .primary_monitor()
            .ok()
            .flatten()
            .ok_or("aucun écran trouvé pour le panneau")?;
        let window = self.controls.open_hidden(&PANEL_WINDOW, &monitor)?;
        // Cliquer ailleurs (ou changer de fenêtre) ferme le panneau.
        let this = self.clone();
        let watched = window.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Focused(false)) {
                this.hide(&watched);
            }
        });
        if !self.controls.wait_until_ready(PANEL_LABEL) {
            let _ = window.destroy();
            return Err("contenu du panneau non chargé à temps".to_string());
        }
        Ok(window)
    }

    /// Pose le panneau au-dessus de l'icône, à la hauteur retenue, puis le montre.
    fn show_above(&self, window: &WebviewWindow, icon: PixelRect) -> Result<(), String> {
        self.update_placement(|placement| placement.icon = Some(icon));
        place_above(&self.controls.app, window, icon, self.placement().height)?;
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())
    }

    /// La hauteur du contenu (points) est retenue ; le panneau posé s'y cale, le bas restant collé à l'icône.
    fn fit(&self, height: f64) -> Result<(), String> {
        if !height.is_finite() {
            return Err("hauteur du panneau invalide".to_string());
        }
        let height = height.clamp(MIN_HEIGHT, MAX_HEIGHT);
        self.update_placement(|placement| placement.height = height);
        let (Some(icon), Some(window)) = (
            self.placement().icon,
            self.controls.app.get_webview_window(PANEL_LABEL),
        ) else {
            return Ok(());
        };
        place_above(&self.controls.app, &window, icon, height)
    }
}

/// Le rectangle de l'icône, en pixels physiques, d'après l'événement de clic de Tauri.
pub fn icon_rect(rect: &tauri::Rect) -> PixelRect {
    let position = rect.position.to_physical::<f64>(1.0);
    let size = rect.size.to_physical::<f64>(1.0);
    PixelRect {
        left: position.x.round() as i32,
        top: position.y.round() as i32,
        right: (position.x + size.width).round() as i32,
        bottom: (position.y + size.height).round() as i32,
    }
}

/// Seule la fenêtre du panneau peut utiliser ses commandes ; son nom vient de Tauri, jamais de la page.
fn is_panel(window: &tauri::Window) -> bool {
    window.label() == PANEL_LABEL
}

/// Échap : le panneau se ferme.
#[tauri::command]
pub fn close_panel(window: tauri::Window, app: AppHandle, panel: State<'_, PanelWindow>) {
    if !is_panel(&window) {
        return;
    }
    if let Some(webview) = app.get_webview_window(PANEL_LABEL) {
        panel.hide(&webview);
    }
}

/// « Quitter Wouzz » du panneau : le même chemin que l'entrée du menu de secours.
#[tauri::command]
pub fn quit_from_panel(window: tauri::Window, app: AppHandle, panel: State<'_, PanelWindow>) {
    if !is_panel(&window) {
        return;
    }
    if let Some(webview) = app.get_webview_window(PANEL_LABEL) {
        panel.hide(&webview);
    }
    super::quit_wouzz_from_panel(&app);
}

/// Le nom du préréglage actif, affiché en tête du panneau.
#[tauri::command]
pub fn panel_preset(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
) -> Option<&'static str> {
    is_panel(&window).then(|| settings.active_preset().name)
}

/// La page du panneau dit la hauteur de son contenu (points) : le cœur s'y cale.
#[tauri::command]
pub fn panel_resize(
    window: tauri::Window,
    panel: State<'_, PanelWindow>,
    height: f64,
) -> Result<(), String> {
    if !is_panel(&window) {
        return Err("commande réservée au panneau".to_string());
    }
    panel.fit(height)
}

/// Seule la raison technique va au journal ; le créateur garde le menu de secours (clic droit).
fn log_failure(reason: &str) {
    eprintln!("panneau de l'icône : {reason}");
}
