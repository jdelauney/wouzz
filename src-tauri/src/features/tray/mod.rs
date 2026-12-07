// Icône de Wouzz près de l'horloge : le clic gauche ouvre le panneau (`panel_window`), qui pilote
// tout ; le clic droit ouvre le menu de secours : démarrer ou arrêter l'enregistrement, quitter.
// Les contrôles ne connaissent pas le calque : ils ne touchent qu'à l'état partagé des effets et à
// l'option « Afficher la frappe » (en mémoire seulement : décochée à chaque lancement).

use crate::features::camera::CameraBubble;
use crate::features::captions::CaptionOption;
use crate::features::input::TypingOption;
use crate::features::overlay::EffectsState;
use crate::features::recording::infrastructure::screen_watch::ScreenWatch;
use crate::features::recording::{RecordingService, SystemSoundOption};
use menu_items::{ID_QUIT, ID_TOGGLE_RECORDING, MenuItems};
use recording_actions::{quit_wouzz, run_recording_action};
use tauri::menu::{Menu, MenuEvent};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

pub use menu_protection::MenuCaptureGuard;
pub use panel_state::{panel_action, panel_snapshot};
pub use panel_toggles::refresh_camera_check;
pub use panel_window::{PanelWindow, close_panel, panel_preset, quit_from_panel};

mod menu_items;
mod menu_protection;
mod panel_placement;
mod panel_state;
mod panel_toggles;
mod panel_window;
mod recording_actions;

const TRAY_ID: &str = "wouzz";
const TOOLTIP: &str = "Wouzz";
const TOOLTIP_RECORDING: &str = "Wouzz – enregistrement en cours";
const TOOLTIP_OVERLAY_FAILED: &str = "Wouzz – l'anneau n'a pas pu s'afficher. Relancez Wouzz.";
const TOOLTIP_CLICKS_FAILED: &str =
    "Wouzz – les effets de clic n'ont pas pu démarrer. Relancez Wouzz.";
const TOOLTIP_KEYS_FAILED: &str =
    "Wouzz – l'affichage des touches n'a pas pu démarrer. Relancez Wouzz.";
const TOOLTIP_HOTKEY_FAILED: &str = "Wouzz – le raccourci Ctrl + Maj + R est déjà pris par une autre application. Le menu de l'icône reste disponible.";

/// Ce qui a pu démarrer : le calque, l'écoute des clics, l'écoute du clavier, le raccourci.
#[derive(Clone, Copy)]
pub struct StartupStatus {
    pub overlay: bool,
    pub clicks: bool,
    pub keys: bool,
    pub hotkey: bool,
}

/// Infobulle selon ce qui a échoué au démarrage ; le calque prime sur les clics, puis sur le clavier, puis sur le raccourci.
fn tooltip(status: StartupStatus) -> &'static str {
    if !status.overlay {
        TOOLTIP_OVERLAY_FAILED
    } else if !status.clicks {
        TOOLTIP_CLICKS_FAILED
    } else if !status.keys {
        TOOLTIP_KEYS_FAILED
    } else if !status.hotkey {
        TOOLTIP_HOTKEY_FAILED
    } else {
        TOOLTIP
    }
}

/// Ce que le panneau et le menu changent : les effets, la frappe, le son du PC, les sous-titres,
/// la bulle caméra, l'enregistrement, et les entrées du menu de secours.
struct MenuControls<R: Runtime> {
    effects: EffectsState,
    typing: TypingOption,
    system_sound: SystemSoundOption,
    captions: CaptionOption,
    camera: CameraBubble,
    service: RecordingService,
    base_tooltip: &'static str,
    items: MenuItems<R>,
}

/// Crée l'icône près de l'horloge et son menu. L'icône reste vivante tant que l'application tourne.
/// Si le calque ou une écoute n'a pas pu démarrer, l'infobulle le dit au créateur.
pub fn start<R: Runtime>(app: &AppHandle<R>, status: StartupStatus) -> tauri::Result<()> {
    let effects = app.state::<EffectsState>().inner().clone();
    let typing = app.state::<TypingOption>().inner().clone();
    let system_sound = app.state::<SystemSoundOption>().inner().clone();
    let captions = app.state::<CaptionOption>().inner().clone();
    let service = app.state::<RecordingService>().inner().clone();
    let camera = app.state::<CameraBubble>().inner().clone();
    let items = MenuItems::new(app)?;
    let menu = items.menu(app)?;
    // Les contrôles restent dans l'état de l'app : la barre d'enregistrement passe par eux aussi.
    app.manage(MenuControls {
        effects,
        typing,
        system_sound,
        captions,
        camera,
        service,
        base_tooltip: tooltip(status),
        items,
    });
    build_tray_icon(app, &menu, status)?;
    // Le panneau se charge caché dès maintenant : le premier clic l'ouvre sans attendre.
    if let Some(panel) = app.try_state::<PanelWindow>() {
        panel.preload();
    }
    Ok(())
}

fn build_tray_icon<R: Runtime>(
    app: &AppHandle<R>,
    menu: &Menu<R>,
    status: StartupStatus,
) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(status))
        .menu(menu)
        // Le menu ne s'ouvre qu'au clic droit : le clic gauche ouvre le panneau.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let controls = app.state::<MenuControls<R>>();
            handle_menu_event(app, &event, &controls);
        })
        .on_tray_icon_event(|tray, event| open_panel_on_left_click(tray.app_handle(), &event));
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Clic gauche relâché sur l'icône : le panneau s'ouvre au-dessus d'elle (ou se ferme).
fn open_panel_on_left_click<R: Runtime>(app: &AppHandle<R>, event: &TrayIconEvent) {
    let TrayIconEvent::Click {
        rect,
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    else {
        return;
    };
    if let Some(panel) = app.try_state::<PanelWindow>() {
        panel.on_icon_click(panel_window::icon_rect(rect));
    }
}

/// Les événements du menu de secours arrivent l'un après l'autre sur le fil principal : deux choix
/// rapides donnent donc un seul état final, et l'entrée est toujours relue depuis cet état.
fn handle_menu_event<R: Runtime>(
    app: &AppHandle<R>,
    event: &MenuEvent,
    controls: &MenuControls<R>,
) {
    match event.id().as_ref() {
        ID_TOGGLE_RECORDING => {
            // Le curseur est sur l'icône : l'écran enregistré est celui où le créateur travaillait.
            let screen = app
                .try_state::<ScreenWatch>()
                .and_then(|watch| watch.working_screen());
            run_recording_action(app, move |service| service.toggle_on(screen));
        }
        ID_QUIT => quit_wouzz(app, &controls.service),
        _ => {}
    }
}

/// « Quitter Wouzz » du panneau : le même chemin que l'entrée du menu (vidéo finalisée d'abord).
fn quit_wouzz_from_panel<R: Runtime>(app: &AppHandle<R>) {
    if let Some(controls) = app.try_state::<MenuControls<R>>() {
        quit_wouzz(app, &controls.service);
    }
}

/// « Arrêter » de la barre d'enregistrement : le même chemin que le menu (même arrêt, mêmes
/// entrées et infobulle remises à jour), mais qui ne démarre jamais une prise.
pub fn stop_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    run_recording_action(app, RecordingService::stop);
}

/// « Pause » de la barre d'enregistrement : même chemin que « Arrêter », sans jamais démarrer de prise.
pub fn pause_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    run_recording_action(app, RecordingService::pause);
}

/// « Reprendre » de la barre d'enregistrement : compte à rebours de 3 secondes, puis la reprise.
pub fn resume_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    run_recording_action(app, RecordingService::resume_after_countdown);
}

/// Ctrl + Maj + R : le même chemin que l'entrée du menu (même état, mêmes entrées et infobulle
/// remises à jour). Un appui pendant un compte à rebours ou un arrêt est ignoré. Sans effet si
/// l'icône n'est pas encore là.
pub fn toggle_recording_from_hotkey<R: Runtime>(app: &AppHandle<R>) {
    run_recording_action(app, RecordingService::toggle);
}
