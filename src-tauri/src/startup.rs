// Démarrage des écoutes (souris, clavier, champ actif), du calque, de la protection du menu de
// l'icône et du raccourci. Un échec n'arrête jamais Wouzz : chaque fonction le dit dans le journal
// et rend `false`, l'icône prévient ensuite le créateur (`StartupStatus`).

use crate::features::camera::CameraBubble;
use crate::features::camera::domain::bubble_corner::BubbleCorner;
use crate::features::input::domain::field_state::SharedFieldState;
use crate::features::input::domain::shortcut::ShortcutAction;
use crate::features::input::domain::typing_option::TypingOption;
use crate::features::input::infrastructure::focus_watcher::UiaFocusWatcher;
use crate::features::input::infrastructure::hotkey::GlobalHotkeys;
use crate::features::input::infrastructure::keyboard_hook::KeyboardHook;
use crate::features::input::infrastructure::mouse_hook::MouseHook;
use crate::features::input::{ClickEvent, KeyEvent};
use crate::features::overlay::infrastructure::overlay_window::{Feeds, OverlayWindow};
use crate::features::overlay::{AnnotationsState, Effect, EffectsState};
use crate::features::recording::infrastructure::toast_notifier::ToastNotifier;
use crate::features::recording::{Notice, Notifier};
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::shape_keeping::keep_chosen_shape;
use crate::features::tray::{MenuCaptureGuard, StartupStatus};
use crate::features::zoom::LiveZoomState;
use crate::features::zoom::infrastructure::magnifier::Magnifier;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use tauri::Manager;

/// Écoutes et calque : ce qui a pu démarrer (le raccourci, lui, se démarre à part).
pub(crate) fn start_inputs_and_overlay(app: &tauri::App, effects: &EffectsState) -> StartupStatus {
    let (click_sender, click_receiver) = mpsc::channel();
    let (key_sender, key_receiver) = mpsc::channel();
    let annotations = AnnotationsState::default();
    let zoom =
        LiveZoomState::default().with_settings(app.state::<SettingsService>().appearance_state());
    let clicks = start_mouse_hook(app, click_sender, annotations.clone(), zoom.clone());
    start_magnifier(app, zoom.clone(), effects.clone());
    let field = SharedFieldState::new();
    let focus = start_focus_watcher(app, field.clone());
    let typing = TypingOption::default();
    let keys = start_keyboard_hook(
        app,
        key_sender,
        field.clone(),
        typing.clone(),
        annotations.clone(),
    ) && focus;
    let feeds = Feeds {
        effects: effects.clone(),
        appearance: app.state::<SettingsService>().appearance_state(),
        annotations: annotations.clone(),
        clicks: click_receiver,
        keys: key_receiver,
        field,
        shape_keeper: keep_shape_keeper(app.handle().clone()),
    };
    let overlay = start_overlay(app, feeds);
    app.manage(typing);
    app.manage(annotations);
    app.manage(zoom);
    StartupStatus {
        overlay,
        clicks,
        keys,
        hotkey: true,
    }
}

/// La forme choisie aux touches est gardée sur un fil à part : le calque, lui, ne touche jamais au disque.
fn keep_shape_keeper(app: tauri::AppHandle) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || {
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || keep_chosen_shape(&app));
    })
}

/// Écoute des clics. Sans elle, les clics n'ont pas d'onde mais l'anneau et Wouzz continuent.
/// L'état géré par Tauri garde le hook en vie tant que Wouzz tourne.
fn start_mouse_hook(
    app: &tauri::App,
    clicks: Sender<ClickEvent>,
    annotations: AnnotationsState,
    zoom: LiveZoomState,
) -> bool {
    match MouseHook::start(clicks, annotations, zoom) {
        Ok(hook) => {
            app.manage(hook);
            true
        }
        Err(reason) => {
            eprintln!("écoute de la souris indisponible : {reason}");
            false
        }
    }
}

/// Fil du zoom en direct. Sans lui, le raccourci du zoom n'a aucun effet (voir `toggle_zoom`) mais le reste
/// continue : seule la raison technique est écrite dans le journal.
fn start_magnifier(app: &tauri::App, zoom: LiveZoomState, effects: EffectsState) {
    let notifier = Arc::new(ToastNotifier::new(app.handle().clone()));
    match Magnifier::start(zoom, effects, notifier) {
        Ok(magnifier) => {
            app.manage(magnifier);
        }
        Err(reason) => eprintln!("zoom en direct indisponible : {reason}"),
    }
}

/// Écoute du clavier. Sans elle, aucun raccourci ne s'affiche mais le reste continue.
/// Seule la raison technique de l'échec est écrite dans le journal, jamais une touche.
fn start_keyboard_hook(
    app: &tauri::App,
    keys: Sender<KeyEvent>,
    field: SharedFieldState,
    typing: TypingOption,
    annotations: AnnotationsState,
) -> bool {
    match KeyboardHook::start(keys, field, typing, annotations) {
        Ok(hook) => {
            app.manage(hook);
            true
        }
        Err(reason) => {
            eprintln!("écoute du clavier indisponible : {reason}");
            false
        }
    }
}

/// Suivi du champ actif (mot de passe ou non). Sans lui l'état reste « inconnu » et aucune touche
/// ne s'affiche : mieux vaut un bandeau muet qu'un mot de passe à l'écran.
fn start_focus_watcher(app: &tauri::App, field: SharedFieldState) -> bool {
    match UiaFocusWatcher::start(field) {
        Ok(watcher) => {
            app.manage(watcher);
            true
        }
        Err(reason) => {
            eprintln!("suivi du champ actif indisponible : {reason}");
            false
        }
    }
}

/// Le calque tourne tant que Wouzz tourne : l'état géré par Tauri le garde en vie.
fn start_overlay(app: &tauri::App, feeds: Feeds) -> bool {
    match OverlayWindow::start(feeds) {
        Ok(overlay) => {
            app.manage(overlay);
            true
        }
        Err(reason) => {
            eprintln!("calque d'effets indisponible : {reason}");
            false
        }
    }
}

/// Le menu de l'icône ne doit pas apparaître dans les vidéos. Sans cette protection, la vidéo
/// pourrait le montrer : on le dit dans le journal, et l'enregistrement reste possible.
pub(crate) fn start_menu_protection(app: &tauri::App) {
    match MenuCaptureGuard::install() {
        Ok(guard) => {
            app.manage(guard);
        }
        Err(reason) => eprintln!("menu de l'icône non protégé de la capture : {reason}"),
    }
}

/// Raccourcis de chaque action (enregistrement, projecteur, annotations, zoom), posés indépendamment d'après la
/// table des réglages : chacun déjà pris ailleurs est dit par sa propre notification, sans gêner les autres.
/// Renvoie `true` si le raccourci de l'enregistrement est posé ; sinon le panneau de l'icône et le menu de secours
/// (clic droit) restent utilisables, et l'infobulle le dit (`StartupStatus`).
pub(crate) fn start_hotkey(app: &tauri::App, notifier: &dyn Notifier) -> bool {
    let table = app.state::<SettingsService>().shortcuts();
    app.state::<AnnotationsState>()
        .set_hold_shortcut(table.get(ShortcutAction::Annotate));
    let handle = app.handle().clone();
    let (hotkeys, status) = GlobalHotkeys::start(table.clone(), move |action| {
        run_action(&handle, action);
    });
    for (action, reason) in status.failures() {
        let shortcut = table.get(action).label();
        eprintln!("raccourci {shortcut} indisponible : {reason}");
        notifier.notify(Notice::ShortcutTaken { action, shortcut });
    }
    if let Some(hotkeys) = hotkeys {
        app.manage(hotkeys);
    }
    status.is_ok(ShortcutAction::Record)
}

/// Ce que fait chaque raccourci. Une action de plus (US-031) ajoute son cas ici.
fn run_action(app: &tauri::AppHandle, action: ShortcutAction) {
    match action {
        ShortcutAction::Record => crate::features::tray::toggle_recording_from_hotkey(app),
        ShortcutAction::Spotlight => toggle_spotlight(app),
        ShortcutAction::Annotate => request_drawing(app),
        ShortcutAction::Zoom => toggle_zoom(app),
        ShortcutAction::BubbleTopLeft => place_bubble(app, BubbleCorner::TopLeft),
        ShortcutAction::BubbleTopRight => place_bubble(app, BubbleCorner::TopRight),
        ShortcutAction::BubbleBottomLeft => place_bubble(app, BubbleCorner::BottomLeft),
        ShortcutAction::BubbleBottomRight => place_bubble(app, BubbleCorner::BottomRight),
        ShortcutAction::BubbleFullscreen => fullscreen_bubble(app),
        ShortcutAction::BubbleToggle => toggle_bubble(app),
        ShortcutAction::PrompterPlayPause => {
            crate::features::prompter::infrastructure::prompter_window::toggle_prompter_playback(
                app,
            )
        }
        ShortcutAction::PrompterRestart => {
            crate::features::prompter::infrastructure::prompter_window::restart_prompter_playback(
                app,
            )
        }
    }
}

/// Allume ou éteint la bulle caméra par le chemin de l'interrupteur du panneau. Comme les autres actions de la
/// bulle, sans effet quand les effets sont coupés. La fenêtre s'ouvre ou se ferme sur un fil à part (voir
/// `run_camera_action`) : le fil des raccourcis et le fil principal ne sont jamais bloqués.
fn toggle_bubble(app: &tauri::AppHandle) {
    let Some(effects) = app.try_state::<EffectsState>() else {
        return;
    };
    if effects.is_active() {
        crate::features::tray::toggle_camera_bubble_from_hotkey(app);
    }
}

/// Envoie la bulle caméra dans un coin de son écran. Le placement parle à la fenêtre (le fil principal
/// répond) : il part sur un fil à part, pour ne bloquer ni le fil des raccourcis ni le fil principal.
fn place_bubble(app: &tauri::AppHandle, corner: BubbleCorner) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(camera) = app.try_state::<CameraBubble>() else {
            return;
        };
        if let Err(reason) = camera.place_in_corner(corner) {
            eprintln!("bulle caméra : {reason}");
        }
    });
}

/// Met la webcam en plein écran. Même fil à part que `place_bubble` : le fil des raccourcis et le fil
/// principal ne sont jamais bloqués.
fn fullscreen_bubble(app: &tauri::AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(camera) = app.try_state::<CameraBubble>() else {
            return;
        };
        if let Err(reason) = camera.fullscreen() {
            eprintln!("bulle caméra : {reason}");
        }
    });
}

/// Change l'interrupteur « Projecteur » (le même que celui du panneau), puis prévient le panneau.
/// Le raccourci tourne sur son propre fil (jamais le fil principal) ; la publication ne prend aucun
/// verrou de la caméra. Effets coupés, l'interrupteur change mais le projecteur reste caché.
fn toggle_spotlight(app: &tauri::AppHandle) {
    let Some(effects) = app.try_state::<EffectsState>() else {
        return;
    };
    effects.toggle_switch(Effect::Spotlight);
    crate::features::tray::publish_panel(app);
}

/// Demande le dessin à la souris ; le calque démarre le maintien s'il voit encore les touches
/// enfoncées. La règle « effets coupés : sans effet » est celle de `AnnotationsState`.
fn request_drawing(app: &tauri::AppHandle) {
    let (Some(effects), Some(annotations)) = (
        app.try_state::<EffectsState>(),
        app.try_state::<AnnotationsState>(),
    ) else {
        return;
    };
    annotations.request_drawing_if(effects.is_active());
}

/// Allume ou éteint le zoom en direct. La règle « effets coupés : rien ne s'allume » est celle de
/// `LiveZoomState::toggle_if` ; sans fil du grossissement, rien ne l'afficherait et le hook souris
/// retiendrait des clics pour rien : le zoom ne s'allume donc pas.
fn toggle_zoom(app: &tauri::AppHandle) {
    let (Some(effects), Some(zoom), Some(_magnifier)) = (
        app.try_state::<EffectsState>(),
        app.try_state::<LiveZoomState>(),
        app.try_state::<Magnifier>(),
    ) else {
        return;
    };
    zoom.toggle_if(effects.is_active());
}
