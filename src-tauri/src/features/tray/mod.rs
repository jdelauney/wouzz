// Icône de Wouzz près de l'horloge et son menu : démarrer ou arrêter l'enregistrement, couper ou
// réactiver les effets, quitter.
// Le menu ne connaît pas le calque : il ne touche qu'à l'état partagé des effets et à l'option
// « Afficher aussi la frappe » (en mémoire seulement : décochée à chaque lancement).

use std::thread;

use crate::features::input::TypingOption;
use crate::features::overlay::EffectsState;
use crate::features::recording::infrastructure::control_windows::ControlWindows;
use crate::features::recording::{
    RecorderError, RecordingControls, SessionError, SharedRecording, ToggleOutcome,
    finish_recording, stop_recording, toggle_recording,
};
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Runtime};

pub use menu_protection::MenuCaptureGuard;

mod menu_protection;

const TRAY_ID: &str = "wouzz";
const ID_TOGGLE_RECORDING: &str = "toggle_recording";

const ID_TOGGLE_EFFECTS: &str = "toggle_effects";
const ID_TOGGLE_TYPING: &str = "toggle_typing";
const ID_QUIT: &str = "quit";
const LABEL_START_RECORDING: &str = "Démarrer l'enregistrement";
const LABEL_STOP_RECORDING: &str = "Arrêter l'enregistrement";
const LABEL_CUT_EFFECTS: &str = "Couper les effets";
const LABEL_ENABLE_EFFECTS: &str = "Activer les effets";
const LABEL_SHOW_TYPING: &str = "Afficher aussi la frappe";
const LABEL_QUIT: &str = "Quitter Wouzz";
const TOOLTIP: &str = "Wouzz";
const TOOLTIP_RECORDING: &str = "Wouzz – enregistrement en cours";
const TOOLTIP_START_FAILED: &str =
    "Wouzz – l'enregistrement n'a pas pu démarrer. Vérifiez votre dossier Vidéos, puis réessayez.";
const TOOLTIP_FINISH_FAILED: &str =
    "Wouzz – la vidéo n'a pas pu être terminée proprement. Vérifiez le dossier Vidéos\\Wouzz.";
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

/// Libellé de l'entrée qui bascule les effets, selon leur état courant.
fn toggle_label(effects_active: bool) -> &'static str {
    if effects_active {
        LABEL_CUT_EFFECTS
    } else {
        LABEL_ENABLE_EFFECTS
    }
}

/// Libellé de l'entrée qui démarre ou arrête l'enregistrement.
fn recording_label(is_recording: bool) -> &'static str {
    if is_recording {
        LABEL_STOP_RECORDING
    } else {
        LABEL_START_RECORDING
    }
}

/// Message de l'infobulle après un échec : en français, sans chemin ni erreur brute.
fn failure_tooltip(error: &SessionError) -> Option<&'static str> {
    match error {
        SessionError::Folder(_) | SessionError::Recorder(RecorderError::Start) => {
            Some(TOOLTIP_START_FAILED)
        }
        SessionError::Recorder(_) => Some(TOOLTIP_FINISH_FAILED),
        // Appui ignoré : l'état ne change pas, rien à dire. Disque plein : une notification l'a déjà dit.
        SessionError::NotReady | SessionError::NotRecording | SessionError::DiskFull => None,
    }
}

/// Ce que le menu change : les effets, l'option de frappe, l'enregistrement, et leurs entrées.
struct MenuControls<R: Runtime> {
    effects: EffectsState,
    typing: TypingOption,
    recording: SharedRecording,
    windows: ControlWindows,
    base_tooltip: &'static str,
    record_item: MenuItem<R>,
    toggle_item: MenuItem<R>,
    typing_item: CheckMenuItem<R>,
}

/// Crée l'icône près de l'horloge et son menu. L'icône reste vivante tant que l'application tourne.
/// Si le calque ou une écoute n'a pas pu démarrer, l'infobulle le dit au créateur.
pub fn start<R: Runtime>(app: &AppHandle<R>, status: StartupStatus) -> tauri::Result<()> {
    let effects = app.state::<EffectsState>().inner().clone();
    let typing = app.state::<TypingOption>().inner().clone();
    let recording = app.state::<SharedRecording>().inner().clone();
    let windows = app.state::<ControlWindows>().inner().clone();

    let record_item = MenuItem::with_id(
        app,
        ID_TOGGLE_RECORDING,
        LABEL_START_RECORDING,
        true,
        None::<&str>,
    )?;
    let toggle_item = MenuItem::with_id(
        app,
        ID_TOGGLE_EFFECTS,
        toggle_label(effects.is_active()),
        true,
        None::<&str>,
    )?;
    let typing_item = CheckMenuItem::with_id(
        app,
        ID_TOGGLE_TYPING,
        LABEL_SHOW_TYPING,
        true,
        typing.is_enabled(),
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, ID_QUIT, LABEL_QUIT, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&record_item, &toggle_item, &typing_item, &quit_item])?;
    let controls = MenuControls {
        effects,
        typing,
        recording,
        windows,
        base_tooltip: tooltip(status),
        record_item,
        toggle_item,
        typing_item,
    };

    // Les contrôles restent dans l'état de l'app : la barre d'enregistrement passe par eux aussi.
    app.manage(controls);

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(status))
        .menu(&menu)
        .on_menu_event(|app, event| {
            let controls = app.state::<MenuControls<R>>();
            handle_menu_event(app, &event, &controls);
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Les événements du menu arrivent l'un après l'autre sur le fil principal : deux choix rapides
/// donnent donc un seul état final, et les entrées sont toujours relues depuis cet état.
fn handle_menu_event<R: Runtime>(
    app: &AppHandle<R>,
    event: &MenuEvent,
    controls: &MenuControls<R>,
) {
    match event.id().as_ref() {
        ID_TOGGLE_EFFECTS => {
            let is_active = controls.effects.toggle();
            if let Err(error) = controls.toggle_item.set_text(toggle_label(is_active)) {
                eprintln!("Mise à jour du menu impossible : {error}");
            }
        }
        ID_TOGGLE_TYPING => {
            // La case se coche d'elle-même au clic ; on la recale sur l'état en mémoire, qui fait foi.
            let is_enabled = controls.typing.toggle();
            if let Err(error) = controls.typing_item.set_checked(is_enabled) {
                eprintln!("Mise à jour du menu impossible : {error}");
            }
        }
        ID_TOGGLE_RECORDING => run_recording_action(app, toggle_recording),
        ID_QUIT => quit_wouzz(app, controls),
        _ => {}
    }
}

/// « Arrêter » de la barre d'enregistrement : le même chemin que le menu (même arrêt, mêmes
/// entrées et infobulle remises à jour), mais qui ne démarre jamais une prise.
pub fn stop_recording_from_bar<R: Runtime>(app: &AppHandle<R>) {
    run_recording_action(app, stop_recording);
}

/// Ctrl + Maj + R : le même chemin que l'entrée du menu (même état, mêmes entrées et infobulle
/// remises à jour). Un appui pendant un compte à rebours ou un arrêt est ignoré. Sans effet si
/// l'icône n'est pas encore là.
pub fn toggle_recording_from_hotkey<R: Runtime>(app: &AppHandle<R>) {
    run_recording_action(app, toggle_recording);
}

/// « Quitter Wouzz » : un enregistrement en cours est d'abord arrêté et sa vidéo finalisée (cela
/// peut prendre quelques secondes, d'où le fil à part), puis Wouzz quitte.
fn quit_wouzz<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    let app = app.clone();
    let recording = controls.recording.clone();
    let windows = controls.windows.clone();
    thread::spawn(move || {
        windows.close_windows();
        if let Err(error) = finish_recording(&recording) {
            // La vidéo déjà encodée reste dans le dossier ; seule la raison technique est journalisée.
            eprintln!("arrêt de l'enregistrement à la sortie : {error:?}");
        }
        app.exit(0);
    });
}

/// Ce qu'on fait de la session partagée et des fenêtres de contrôle (démarrer/arrêter, ou arrêter).
type RecordingAction = fn(&SharedRecording, &dyn RecordingControls) -> ToggleOutcome;

/// Démarrer (compte à rebours compris) ou arrêter peut durer plusieurs secondes : on le fait sur un
/// fil à part, pour que le menu et l'icône restent réactifs. Un second appui pendant ce temps est
/// ignoré.
fn run_recording_action<R: Runtime>(app: &AppHandle<R>, action: RecordingAction) {
    let app = app.clone();
    thread::spawn(move || perform_recording_action(&app, action));
}

/// Fait l'action puis remet à jour l'entrée du menu et l'infobulle ; rend la main quand c'est
/// fini (la vidéo est alors finalisée). Sans effet si l'icône n'est pas encore là.
fn perform_recording_action<R: Runtime>(app: &AppHandle<R>, action: RecordingAction) {
    let Some(controls) = app.try_state::<MenuControls<R>>() else {
        return;
    };
    let outcome = action(&controls.recording, &controls.windows);
    if matches!(outcome, ToggleOutcome::Busy) {
        return;
    }
    if matches!(outcome, ToggleOutcome::Started) {
        watch_disk_space(app, &controls.recording);
    }
    let is_recording = controls.recording.is_recording();
    if let Err(error) = controls.record_item.set_text(recording_label(is_recording)) {
        eprintln!("Mise à jour du menu impossible : {error}");
    }
    let tooltip = match &outcome {
        ToggleOutcome::Failed(error) => failure_tooltip(error).unwrap_or(controls.base_tooltip),
        _ if is_recording => TOOLTIP_RECORDING,
        _ => controls.base_tooltip,
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip));
    }
}

/// Un disque qui se remplit arrête l'enregistrement par le même chemin que « Arrêter » : fenêtres
/// fermées, menu et infobulle remis à « prêt ». Le message part ensuite, vidéo finalisée.
fn watch_disk_space<R: Runtime>(app: &AppHandle<R>, recording: &SharedRecording) {
    let app = app.clone();
    recording.watch_disk_space(Box::new(move || {
        perform_recording_action(&app, stop_recording);
    }));
}
