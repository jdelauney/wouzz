// Icône de Wouzz près de l'horloge : le clic gauche ouvre le panneau (`panel_window`), le clic droit
// ouvre le menu de secours : démarrer ou arrêter l'enregistrement, quitter.
// Provisoire jusqu'à T47 : les cases du menu (effets, bulle caméra, frappe, son du PC, sous-titres)
// y restent, le temps qu'elles passent au panneau.
// Le menu ne connaît pas le calque : il ne touche qu'à l'état partagé des effets et à l'option
// « Afficher aussi la frappe » (en mémoire seulement : décochée à chaque lancement).

use std::sync::atomic::AtomicBool;

use crate::features::camera::CameraBubble;
use crate::features::captions::CaptionOption;
use crate::features::captions::infrastructure::model_window::{CaptionModelWindow, ModelOrigin};
use crate::features::input::TypingOption;
use crate::features::overlay::EffectsState;
use crate::features::recording::infrastructure::screen_watch::ScreenWatch;
use crate::features::recording::{RecordingService, SystemSoundOption};
use crate::features::settings::SettingsService;
use menu_items::{
    ID_QUIT, ID_TOGGLE_CAMERA_BUBBLE, ID_TOGGLE_CAPTIONS, ID_TOGGLE_EFFECTS, ID_TOGGLE_PAUSE,
    ID_TOGGLE_RECORDING, ID_TOGGLE_SYSTEM_SOUND, ID_TOGGLE_TYPING, InitialState, MenuItems,
    system_sound_label, toggle_label,
};
use recording_actions::{quit_wouzz, run_recording_action};
use tauri::menu::{Menu, MenuEvent};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

pub use menu_protection::MenuCaptureGuard;
pub use panel_state::{panel_action, panel_snapshot};
pub use panel_window::{PanelWindow, close_panel, panel_preset, quit_from_panel};

mod menu_items;
mod menu_protection;
mod panel_placement;
mod panel_state;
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

/// Ce que le menu change : les effets, l'option de frappe, le son du PC, l'enregistrement, et leurs entrées.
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
    let items = MenuItems::new(
        app,
        &InitialState {
            effects_active: effects.is_active(),
            typing_enabled: typing.is_enabled(),
            system_sound_enabled: system_sound.is_enabled(),
            captions_enabled: captions.is_enabled(),
        },
    )?;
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

/// Les événements du menu arrivent l'un après l'autre sur le fil principal : deux choix rapides
/// donnent donc un seul état final, et les entrées sont toujours relues depuis cet état.
fn handle_menu_event<R: Runtime>(
    app: &AppHandle<R>,
    event: &MenuEvent,
    controls: &MenuControls<R>,
) {
    match event.id().as_ref() {
        ID_TOGGLE_EFFECTS => toggle_effects(app, controls),
        ID_TOGGLE_CAMERA_BUBBLE => toggle_camera_bubble(app, controls),
        ID_TOGGLE_TYPING => toggle_typing(app, controls),
        ID_TOGGLE_SYSTEM_SOUND => toggle_system_sound(controls),
        ID_TOGGLE_CAPTIONS => toggle_captions(app, controls),
        ID_TOGGLE_RECORDING => {
            // Le curseur est sur l'icône : l'écran enregistré est celui où le créateur travaillait.
            let screen = app
                .try_state::<ScreenWatch>()
                .and_then(|watch| watch.working_screen());
            run_recording_action(app, move |service| service.toggle_on(screen));
        }
        ID_TOGGLE_PAUSE => run_recording_action(app, RecordingService::toggle_pause),
        ID_QUIT => quit_wouzz(app, &controls.service),
        _ => {}
    }
}

/// Coupe ou réactive les effets ; le libellé du menu suit l'état. La bulle caméra suit aussi :
/// effets coupés, elle disparaît (la webcam s'éteint) ; rétablis, elle revient si la case est cochée.
fn toggle_effects<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    let is_active = controls.effects.toggle();
    if let Err(error) = controls.items.effects.set_text(toggle_label(is_active)) {
        eprintln!("Mise à jour du menu impossible : {error}");
    }
    run_camera_action(app, controls, CameraBubble::sync_with_effects);
    panel_state::publish(app);
}

/// Active ou coupe « Afficher aussi la frappe ». La case du menu se recale sur l'état en mémoire,
/// qui fait foi (elle se coche d'elle-même au clic) ; le panneau reçoit le nouvel état.
fn toggle_typing<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    let is_enabled = controls.typing.toggle();
    if let Err(error) = controls.items.typing.set_checked(is_enabled) {
        eprintln!("Mise à jour du menu impossible : {error}");
    }
    panel_state::publish(app);
}

/// Allume ou éteint la bulle caméra (case du menu).
fn toggle_camera_bubble<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    run_camera_action(app, controls, |camera| {
        camera.toggle();
    });
}

/// Créer la WebView2 de la bulle bloque le fil qui la crée (et se bloque elle-même sur le fil
/// principal, où tourne ce menu) : le travail part sur un fil à part, puis la case se recale sur
/// l'état réel (elle se décoche si la bulle n'a pas pu s'ouvrir).
fn run_camera_action<R: Runtime>(
    app: &AppHandle<R>,
    controls: &MenuControls<R>,
    action: impl FnOnce(&CameraBubble) + Send + 'static,
) {
    let camera = controls.camera.clone();
    let app = app.clone();
    std::thread::spawn(move || {
        action(&camera);
        set_camera_check(&app, &camera);
    });
}

fn set_camera_check<R: Runtime>(app: &AppHandle<R>, camera: &CameraBubble) {
    let Some(controls) = app.try_state::<MenuControls<R>>() else {
        return;
    };
    if let Err(error) = controls
        .items
        .camera_bubble
        .set_checked(camera.is_checked())
    {
        eprintln!("Mise à jour du menu impossible : {error}");
    }
}

/// La bulle s'est fermée d'elle-même (webcam absente, occupée ou refusée) : la case se décoche.
pub fn refresh_camera_check<R: Runtime>(app: &AppHandle<R>) {
    let camera = app.state::<CameraBubble>().inner().clone();
    set_camera_check(app, &camera);
}

/// Coche ou décoche le son du PC, comme l'entrée du menu.
fn toggle_system_sound<R: Runtime>(controls: &MenuControls<R>) {
    // Lue au démarrage de l'enregistrement suivant ; la case se recale sur l'état en mémoire.
    // Pendant un enregistrement, le libellé le dit : la vidéo en cours n'est pas touchée.
    let is_enabled = controls.system_sound.toggle();
    let label = system_sound_label(controls.service.is_recording());
    let items = &controls.items;
    if items.system_sound.set_checked(is_enabled).is_err()
        || items.system_sound.set_text(label).is_err()
    {
        eprintln!("Mise à jour du menu impossible");
    }
}

/// Coche ou décoche « Sous-titres » : lue au démarrage de l'enregistrement suivant, et gardée dans
/// les réglages pour le prochain lancement. La case se recale sur l'état en mémoire, qui fait foi.
/// Première coche, modèle absent : la case reste décochée et une fenêtre annonce le téléchargement ;
/// elle ne se coche qu'une fois le modèle posé.
fn toggle_captions<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    let model = app.state::<CaptionModelWindow>().inner().clone();
    if controls.captions.is_enabled() || model.is_model_present() {
        let is_enabled = controls.captions.toggle();
        apply_captions(app, controls, is_enabled);
        return;
    }
    apply_captions(app, controls, false);
    // La fenêtre bloque le fil qui l'ouvre (WebView2) : elle s'ouvre sur un fil à part.
    let app = app.clone();
    std::thread::spawn(move || {
        // Le menu n'a pas de fin à abandonner : le drapeau reste baissé, rien ne l'abandonne.
        if !model.ask(ModelOrigin::Checkbox, &AtomicBool::new(false)) {
            return;
        }
        if let Some(controls) = app.try_state::<MenuControls<R>>() {
            controls.captions.set(true);
            apply_captions(&app, &controls, true);
        }
    });
}

/// Montre l'état de la case dans le menu et le garde dans les réglages.
fn apply_captions<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>, is_enabled: bool) {
    if controls.items.captions.set_checked(is_enabled).is_err() {
        eprintln!("Mise à jour du menu impossible");
    }
    if app
        .state::<SettingsService>()
        .save_captions_enabled(is_enabled)
        .is_err()
    {
        eprintln!("Réglages : la case « Sous-titres » n'a pas pu être gardée");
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
