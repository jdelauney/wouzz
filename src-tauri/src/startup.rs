// Démarrage des écoutes (souris, clavier, champ actif), du calque, de la protection du menu de
// l'icône et du raccourci. Un échec n'arrête jamais Wouzz : chaque fonction le dit dans le journal
// et rend `false`, l'icône prévient ensuite le créateur (`StartupStatus`).

use crate::features::input::domain::field_state::SharedFieldState;
use crate::features::input::domain::typing_option::TypingOption;
use crate::features::input::infrastructure::focus_watcher::UiaFocusWatcher;
use crate::features::input::infrastructure::hotkey::GlobalHotkeys;
use crate::features::input::infrastructure::keyboard_hook::KeyboardHook;
use crate::features::input::infrastructure::mouse_hook::MouseHook;
use crate::features::input::{ClickEvent, KeyEvent};
use crate::features::overlay::domain::ring::Ring;
use crate::features::overlay::infrastructure::overlay_window::{Feeds, OverlayWindow};
use crate::features::overlay::{AnnotationsState, EffectsState, SpotlightState};
use crate::features::recording::{Notice, Notifier};
use crate::features::tray::{MenuCaptureGuard, StartupStatus};
use std::sync::mpsc::{self, Sender};
use tauri::Manager;

/// Écoutes et calque : ce qui a pu démarrer (le raccourci, lui, se démarre à part).
pub(crate) fn start_inputs_and_overlay(app: &tauri::App, effects: &EffectsState) -> StartupStatus {
    let (click_sender, click_receiver) = mpsc::channel();
    let (key_sender, key_receiver) = mpsc::channel();
    let annotations = AnnotationsState::default();
    let clicks = start_mouse_hook(app, click_sender, annotations.clone());
    let field = SharedFieldState::new();
    let focus = start_focus_watcher(app, field.clone());
    let typing = TypingOption::default();
    // Les raccourcis (posés plus tard) changent ces états ; le calque les lit à chaque image.
    let spotlight = SpotlightState::default();
    let keys = start_keyboard_hook(
        app,
        key_sender,
        field.clone(),
        typing.clone(),
        annotations.clone(),
    ) && focus;
    let feeds = Feeds {
        effects: effects.clone(),
        spotlight: spotlight.clone(),
        annotations: annotations.clone(),
        clicks: click_receiver,
        keys: key_receiver,
        field,
    };
    let overlay = start_overlay(app, feeds);
    app.manage(typing);
    app.manage(spotlight);
    app.manage(annotations);
    StartupStatus {
        overlay,
        clicks,
        keys,
        hotkey: true,
    }
}

/// Écoute des clics. Sans elle, les clics n'ont pas d'onde mais l'anneau et Wouzz continuent.
/// L'état géré par Tauri garde le hook en vie tant que Wouzz tourne.
fn start_mouse_hook(
    app: &tauri::App,
    clicks: Sender<ClickEvent>,
    annotations: AnnotationsState,
) -> bool {
    match MouseHook::start(clicks, annotations) {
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
    match OverlayWindow::start(Ring::default(), feeds) {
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

/// Raccourcis Ctrl + Maj + R (enregistrement), S (projecteur) et D (annotations), posés indépendamment :
/// chacun déjà pris ailleurs est dit par sa propre notification, sans gêner l'autre. Renvoie `true`
/// si Ctrl + Maj + R est posé ; sinon le menu de l'icône reste utilisable et l'infobulle le dit
/// (`StartupStatus`).
pub(crate) fn start_hotkey(app: &tauri::App, notifier: &dyn Notifier) -> bool {
    let recording_handle = app.handle().clone();
    let spotlight_handle = app.handle().clone();
    let annotation_handle = app.handle().clone();
    let (hotkeys, status) = GlobalHotkeys::start(
        move || crate::features::tray::toggle_recording_from_hotkey(&recording_handle),
        move || toggle_spotlight(&spotlight_handle),
        move || request_drawing(&annotation_handle),
    );
    if let Err(reason) = &status.recording {
        eprintln!("raccourci Ctrl + Maj + R indisponible : {reason}");
        notifier.notify(Notice::HotkeyTaken);
    }
    if let Err(reason) = &status.spotlight {
        eprintln!("raccourci Ctrl + Maj + S indisponible : {reason}");
        notifier.notify(Notice::SpotlightHotkeyTaken);
    }
    if let Err(reason) = &status.annotation {
        eprintln!("raccourci Ctrl + Maj + D indisponible : {reason}");
        notifier.notify(Notice::AnnotationHotkeyTaken);
    }
    if let Some(hotkeys) = hotkeys {
        app.manage(hotkeys);
    }
    status.recording.is_ok()
}

/// Allume ou éteint le projecteur ; la règle « effets coupés : rien ne s'allume » est celle de
/// `SpotlightState::toggle_if`.
fn toggle_spotlight(app: &tauri::AppHandle) {
    let (Some(effects), Some(spotlight)) = (
        app.try_state::<EffectsState>(),
        app.try_state::<SpotlightState>(),
    ) else {
        return;
    };
    spotlight.toggle_if(effects.is_active());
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
