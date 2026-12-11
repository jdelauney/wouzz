// Icône de Wouzz près de l'horloge : le clic gauche ouvre le panneau (`panel_window`), qui pilote
// tout ; le clic droit ouvre le menu de secours : démarrer ou arrêter l'enregistrement, les Réglages, quitter.
// `MenuControls` reçoit à la construction ce que le panneau et le menu touchent ; `PanelController`
// fait les changements et publie l'état au panneau, quel que soit le chemin (raccourci, barre, menu).

use std::sync::Arc;

use crate::features::camera::CameraBubble;
use crate::features::captions::CaptionOption;
use crate::features::captions::infrastructure::model_window::CaptionModelWindow;
use crate::features::input::TypingOption;
use crate::features::input::domain::shortcut::ShortcutAction;
use crate::features::overlay::EffectsState;
use crate::features::recording::infrastructure::microphone_list::{
    MicrophoneList, WasapiMicrophoneList,
};
use crate::features::recording::infrastructure::screen_watch::ScreenWatch;
use crate::features::recording::{MicrophoneOption, RecordingService, SystemSoundOption};
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::settings_window::SettingsWindow;
use menu_items::{ID_QUIT, ID_SETTINGS, ID_TOGGLE_RECORDING, MenuItems};
use panel_mic_watch::PanelMicWatch;
use panel_placement::{PixelRect, panel_position};
use panel_state::{AppPanelSink, PanelController};
use panel_window::PANEL_WIDTH;
use recording_actions::{BaseTooltip, RecordingOp};
use tauri::menu::{Menu, MenuEvent};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow};

pub use menu_protection::MenuCaptureGuard;
pub use panel_presets::{choose_preset, panel_choose_preset};
pub use panel_state::{
    panel_action, panel_choose_microphone, panel_snapshot, publish as publish_panel,
};
pub use panel_toggles::refresh_camera_switch;
pub use panel_window::{PANEL_LABEL, PanelWindow, close_panel, panel_resize, quit_from_panel};
pub use recording_actions::refresh_base_tooltip;

mod menu_items;
mod menu_protection;
mod panel_mic_watch;
mod panel_microphone;
mod panel_placement;
mod panel_presets;
mod panel_state;
#[cfg(test)]
mod panel_tests;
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

/// L'infobulle quand le raccourci de l'enregistrement (`shortcut`, par exemple « Ctrl + Maj + R ») est déjà pris.
fn hotkey_failed_tooltip(shortcut: &str) -> String {
    format!(
        "Wouzz – le raccourci {shortcut} est déjà pris par une autre application. Le panneau de l'icône reste disponible."
    )
}

/// Ce qui a pu démarrer : le calque, l'écoute des clics, l'écoute du clavier, le raccourci.
#[derive(Clone, Copy)]
pub struct StartupStatus {
    pub overlay: bool,
    pub clicks: bool,
    pub keys: bool,
    pub hotkey: bool,
}

/// Infobulle selon ce qui a échoué au démarrage ; le calque prime sur les clics, puis sur le clavier, puis sur le raccourci.
fn tooltip(status: StartupStatus, recording_shortcut: &str) -> String {
    if !status.overlay {
        TOOLTIP_OVERLAY_FAILED.to_string()
    } else if !status.clicks {
        TOOLTIP_CLICKS_FAILED.to_string()
    } else if !status.keys {
        TOOLTIP_KEYS_FAILED.to_string()
    } else if !status.hotkey {
        hotkey_failed_tooltip(recording_shortcut)
    } else {
        TOOLTIP.to_string()
    }
}

/// Ce que le panneau et le menu changent : les effets, la frappe, le son du PC, les sous-titres,
/// la bulle caméra, l'enregistrement, et les entrées du menu de secours. Reçu à la construction
/// (voir `start`) ; `PanelController` le lit et le change par le port `PanelDeps`.
struct MenuControls<R: Runtime> {
    app: AppHandle<R>,
    effects: EffectsState,
    typing: TypingOption,
    system_sound: SystemSoundOption,
    microphone: MicrophoneOption,
    microphone_list: Arc<dyn MicrophoneList>,
    /// La jauge et la relecture de la liste, tant que le panneau est ouvert.
    mic_watch: PanelMicWatch,
    captions: CaptionOption,
    captions_model: CaptionModelWindow,
    camera: CameraBubble,
    service: RecordingService,
    panel: PanelWindow,
    settings: SettingsWindow,
    base_tooltip: BaseTooltip,
    items: MenuItems<R>,
}

/// Crée l'icône près de l'horloge et son menu. L'icône reste vivante tant que l'application tourne.
/// Si le calque ou une écoute n'a pas pu démarrer, l'infobulle le dit au créateur.
pub fn start(app: &AppHandle, status: StartupStatus) -> tauri::Result<()> {
    let items = MenuItems::new(app)?;
    let menu = items.menu(app)?;
    let recording_shortcut = app
        .state::<SettingsService>()
        .shortcuts()
        .get(ShortcutAction::Record)
        .label();
    let base_tooltip = BaseTooltip::new(status, recording_shortcut);
    let controls = MenuControls {
        app: app.clone(),
        effects: app.state::<EffectsState>().inner().clone(),
        typing: app.state::<TypingOption>().inner().clone(),
        system_sound: app.state::<SystemSoundOption>().inner().clone(),
        microphone: app.state::<MicrophoneOption>().inner().clone(),
        microphone_list: Arc::new(WasapiMicrophoneList),
        mic_watch: PanelMicWatch::default(),
        captions: app.state::<CaptionOption>().inner().clone(),
        captions_model: app.state::<CaptionModelWindow>().inner().clone(),
        camera: app.state::<CameraBubble>().inner().clone(),
        service: app.state::<RecordingService>().inner().clone(),
        panel: app.state::<PanelWindow>().inner().clone(),
        settings: app.state::<SettingsWindow>().inner().clone(),
        base_tooltip: base_tooltip.clone(),
        items,
    };
    controls.begin_presets();
    // Les contrôles restent dans l'état de l'app : la barre d'enregistrement passe par eux aussi.
    let sink = AppPanelSink { app: app.clone() };
    app.manage(PanelController::new(Arc::new(controls), Arc::new(sink)));
    // L'infobulle de base est relue après chaque attribution (`refresh_base_tooltip`) : elle est gardée dans l'app.
    app.manage(base_tooltip.clone());
    build_tray_icon(app, &menu, &base_tooltip.text())?;
    // Le panneau se charge caché dès maintenant : le premier clic l'ouvre sans attendre.
    if let Some(panel) = app.try_state::<PanelWindow>() {
        panel.preload();
    }
    Ok(())
}

fn build_tray_icon<R: Runtime>(
    app: &AppHandle<R>,
    menu: &Menu<R>,
    base_tooltip: &str,
) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(base_tooltip)
        .menu(menu)
        // Le menu ne s'ouvre qu'au clic droit : le clic gauche ouvre le panneau.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let controller = app.state::<PanelController>();
            handle_menu_event(app, &event, &controller);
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

/// Pose le panneau, `height` points de haut, au-dessus de l'icône et dans la zone de travail de son écran.
fn place_above(
    app: &AppHandle,
    window: &WebviewWindow,
    icon: PixelRect,
    height: f64,
) -> Result<(), String> {
    let monitor = monitor_of(app, icon)?;
    let scale = monitor.scale_factor();
    let work = work_rect(&monitor);
    let width = (PANEL_WIDTH * scale).round() as i32;
    let height = ((height * scale).round() as i32).min(work.bottom - work.top);
    let (x, y) = panel_position(icon, width, height, work);
    let position = PhysicalPosition::new(x, y);
    // Position avant et après la taille : un écran d'une autre échelle peut la changer.
    window.set_position(position).map_err(|e| e.to_string())?;
    window
        .set_size(PhysicalSize::new(width as u32, height as u32))
        .map_err(|e| e.to_string())?;
    window.set_position(position).map_err(|e| e.to_string())
}

/// L'écran de l'icône, ou le principal à défaut.
fn monitor_of(app: &AppHandle, icon: PixelRect) -> Result<Monitor, String> {
    app.monitor_from_point(
        f64::from((icon.left + icon.right) / 2),
        f64::from((icon.top + icon.bottom) / 2),
    )
    .ok()
    .flatten()
    .or_else(|| app.primary_monitor().ok().flatten())
    .ok_or_else(|| "aucun écran trouvé pour le panneau".to_string())
}

/// La zone de travail de l'écran (hors barre des tâches), en pixels physiques.
fn work_rect(monitor: &Monitor) -> PixelRect {
    let work = monitor.work_area();
    PixelRect {
        left: work.position.x,
        top: work.position.y,
        right: work.position.x + work.size.width as i32,
        bottom: work.position.y + work.size.height as i32,
    }
}

/// Les événements du menu de secours arrivent l'un après l'autre sur le fil principal : deux choix
/// rapides donnent donc un seul état final, et l'entrée est toujours relue depuis cet état.
fn handle_menu_event<R: Runtime>(
    app: &AppHandle<R>,
    event: &MenuEvent,
    controller: &PanelController,
) {
    match event.id().as_ref() {
        ID_TOGGLE_RECORDING => {
            // Le curseur est sur l'icône : l'écran enregistré est celui où le créateur travaillait.
            let screen = app
                .try_state::<ScreenWatch>()
                .and_then(|watch| watch.working_screen());
            controller.recording_later(RecordingOp::ToggleOn(screen));
        }
        // Sur le fil principal : l'ouverture part sur un fil à part, elle ne bloque pas le menu.
        ID_SETTINGS => controller.open_settings(),
        ID_QUIT => controller.quit(),
        _ => {}
    }
}

/// « Quitter Wouzz » du panneau : le même chemin que l'entrée du menu (vidéo finalisée d'abord).
fn quit_wouzz_from_panel<R: Runtime>(app: &AppHandle<R>) {
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.quit();
    }
}

/// Envoie une opération d'enregistrement sur un fil à part, par le chemin commun (menu, raccourci,
/// barre et panneau passent tous par là).
fn record_later<R: Runtime>(app: &AppHandle<R>, op: RecordingOp) {
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.recording_later(op);
    }
}

/// « Arrêter » de la barre d'enregistrement : le même chemin que le menu (même arrêt, mêmes
/// entrées et infobulle remises à jour), mais qui ne démarre jamais une prise.
pub fn stop_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    record_later(app, RecordingOp::Stop);
}

/// « Pause » de la barre d'enregistrement : même chemin que « Arrêter », sans jamais démarrer de prise.
pub fn pause_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    record_later(app, RecordingOp::Pause);
}

/// « Reprendre » de la barre d'enregistrement : compte à rebours de 3 secondes, puis la reprise.
pub fn resume_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    record_later(app, RecordingOp::Resume);
}

/// Le raccourci « Bulle caméra » : le même chemin que l'interrupteur du panneau (réglage gardé, panneau et
/// Réglages prévenus, fenêtre ouverte ou fermée sur un fil à part). Une ouverture ou fermeture en cours est ignorée.
pub fn toggle_camera_bubble_from_hotkey<R: Runtime>(app: &AppHandle<R>) {
    if let Some(controller) = app.try_state::<PanelController>() {
        controller.dispatch(panel_state::PanelAction::CameraBubble);
    }
}

/// Ctrl + Maj + R : le même chemin que l'entrée du menu (même état, mêmes entrées et infobulle
/// remises à jour). Un appui pendant un compte à rebours ou un arrêt est ignoré. Sans effet si
/// l'icône n'est pas encore là.
pub fn toggle_recording_from_hotkey<R: Runtime>(app: &AppHandle<R>) {
    record_later(app, RecordingOp::Toggle);
}
