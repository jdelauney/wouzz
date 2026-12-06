// Point d'entrée du cœur de Wouzz : assemble les plugins, le calque d'effets et les commandes Tauri.
// Les fonctionnalités (icône, capture, son, transcription…) s'ajoutent ici au fil des user stories.

pub mod features {
    pub mod input;
    pub mod overlay;
    pub mod recording;
    pub mod settings;
    pub mod tray;
}

use features::input::domain::field_state::SharedFieldState;
use features::input::domain::typing_option::TypingOption;
use features::input::infrastructure::focus_watcher::UiaFocusWatcher;
use features::input::infrastructure::hotkey::RecordingHotkey;
use features::input::infrastructure::keyboard_hook::KeyboardHook;
use features::input::infrastructure::mouse_hook::MouseHook;
use features::input::{ClickEvent, KeyEvent};
use features::overlay::EffectsState;
use features::overlay::domain::ring::Ring;
use features::overlay::infrastructure::overlay_window::{Feeds, OverlayWindow};
use features::recording::infrastructure::control_windows::{ControlWindows, window_ready};
use features::recording::infrastructure::disk_space::{VolumeDiskSpace, configured_limits};
use features::recording::infrastructure::mic_warning_window::{
    MicWarningWindow, answer_mic_warning, mic_warning_kind, open_microphone_settings,
};
use features::recording::infrastructure::microphone_probe::WasapiProbe;
use features::recording::infrastructure::toast_notifier::ToastNotifier;
use features::recording::{
    DiskGuard, MicrophoneGate, Notice, Notifier, RecordingService, SharedRecording,
};
use features::settings::SettingsService;
use features::settings::infrastructure::mic_check as mic;
use features::settings::infrastructure::onboarding_window::{
    finish_onboarding, onboarding_ready, quit_onboarding,
};
use features::tray::{MenuCaptureGuard, StartupStatus};
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use tauri::Manager;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

/// Délai maximal laissé à la finalisation d'une vidéo quand Wouzz se ferme sans passer par le menu.
const EXIT_FINISH_LIMIT: Duration = Duration::from_secs(10);

/// Un seul Wouzz à la fois : deux anneaux décalés rendraient la vidéo illisible.
/// Le mutex nommé reste tenu jusqu'à la fin du processus (sa poignée n'est jamais fermée).
fn is_first_instance() -> bool {
    // SAFETY : appel Win32 sans pointeur à garder ; le nom est une chaîne statique valide.
    let created = unsafe { CreateMutexW(None, false, w!("Local\\Wouzz.SingleInstance")) };
    // SAFETY : lecture du dernier code d'erreur du fil courant, juste après l'appel.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // Mutex impossible à créer : mieux vaut démarrer que rester muet, on se croit seul.
    created.is_err() || !already_exists
}

/// Écoute des clics. Sans elle, les clics n'ont pas d'onde mais l'anneau et Wouzz continuent.
/// L'état géré par Tauri garde le hook en vie tant que Wouzz tourne.
fn start_mouse_hook(app: &tauri::App, clicks: Sender<ClickEvent>) -> bool {
    match MouseHook::start(clicks) {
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
) -> bool {
    match KeyboardHook::start(keys, field, typing) {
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
fn start_menu_protection(app: &tauri::App) {
    match MenuCaptureGuard::install() {
        Ok(guard) => {
            app.manage(guard);
        }
        Err(reason) => eprintln!("menu de l'icône non protégé de la capture : {reason}"),
    }
}

/// L'enregistrement : sa session (avec la surveillance du disque) et ses fenêtres de contrôle.
fn manage_recording(app: &tauri::App, notifier: &Arc<dyn Notifier>) {
    let guard = DiskGuard::new(
        Arc::new(VolumeDiskSpace),
        Arc::clone(notifier),
        configured_limits(),
    );
    let windows = ControlWindows::new(app.handle().clone());
    let shared = SharedRecording::for_screen(guard);
    // Avant le compte à rebours, un micro absent ou refusé par Windows s'annonce dans la fenêtre « mic-warning ».
    let warning = MicWarningWindow::new(windows.clone());
    let gate = MicrophoneGate::new(Arc::new(WasapiProbe), Arc::new(warning.clone()));
    // La commande `window_ready` lit les fenêtres dans l'état de l'app ; le service en tient une copie.
    app.manage(
        RecordingService::new(shared, Arc::new(windows.clone()), Arc::clone(notifier))
            .with_microphone_gate(Arc::new(gate)),
    );
    app.manage(windows);
    app.manage(warning);
}

/// Raccourci Ctrl + Maj + R. S'il est déjà pris, le menu de l'icône reste utilisable ; l'infobulle
/// le dit (`StartupStatus`) et une notification le dit une fois.
fn start_hotkey(app: &tauri::App, notifier: &dyn Notifier) -> bool {
    let handle = app.handle().clone();
    match RecordingHotkey::start(move || features::tray::toggle_recording_from_hotkey(&handle)) {
        Ok(hotkey) => {
            app.manage(hotkey);
            true
        }
        Err(reason) => {
            eprintln!("raccourci Ctrl + Maj + R indisponible : {reason}");
            notifier.notify(Notice::HotkeyTaken);
            false
        }
    }
}

/// Démarre les écoutes, le calque et l'icône. Un échec n'arrête pas Wouzz : l'icône prévient le créateur.
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Les réglages d'abord : le préréglage actif (« Tutoriel » si le fichier manque ou est abîmé)
    // décide des effets montrés dès le lancement ; pendant l'accueil ils restent éteints.
    let settings = SettingsService::load_from_app_data();
    let effects = EffectsState::with_active(settings.has_effects_at_launch());
    app.manage(settings);
    let (click_sender, click_receiver) = mpsc::channel();
    let (key_sender, key_receiver) = mpsc::channel();
    let clicks = start_mouse_hook(app, click_sender);
    let field = SharedFieldState::new();
    let focus = start_focus_watcher(app, field.clone());
    let typing = TypingOption::default();
    let keys = start_keyboard_hook(app, key_sender, field.clone(), typing.clone()) && focus;
    let feeds = Feeds {
        effects: effects.clone(),
        clicks: click_receiver,
        keys: key_receiver,
        field,
    };
    let overlay = start_overlay(app, feeds);
    app.manage(effects);
    app.manage(typing);
    let notifier: Arc<dyn Notifier> = Arc::new(ToastNotifier::new(app.handle().clone()));
    manage_recording(app, &notifier);
    start_menu_protection(app);
    let hotkey = start_hotkey(app, notifier.as_ref());
    let status = StartupStatus {
        overlay,
        clicks,
        keys,
        hotkey,
    };
    // L'accueil (premier lancement) montre l'icône à « Terminer » ; sinon elle est là tout de suite.
    features::settings::infrastructure::onboarding_window::launch(app, status)?;
    Ok(())
}

/// Quelle que soit la façon de quitter, la vidéo en cours est finalisée et gardée, et le calque
/// (donc l'anneau) est encore là jusqu'à la dernière image. Ceci tourne sur le fil principal : un
/// démarrage en cours peut attendre ce fil pour créer ses fenêtres tout en tenant le verrou de la
/// session ; l'attente est donc bornée, au lieu de bloquer Wouzz pour toujours.
fn finish_recording_on_exit(app: &tauri::AppHandle) {
    let Some(service) = app.try_state::<RecordingService>() else {
        return;
    };
    match service.finish_within(EXIT_FINISH_LIMIT) {
        Some(Err(error)) => eprintln!("arrêt de l'enregistrement à la sortie : {error:?}"),
        None => eprintln!("arrêt de l'enregistrement à la sortie : délai dépassé"),
        Some(Ok(())) => {}
    }
}

/// Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, on arrête les hooks puis le calque ici.
fn stop_features(app: &tauri::AppHandle) {
    // Le raccourci d'abord : plus aucune prise ne peut démarrer pendant la finalisation.
    if let Some(hotkey) = app.try_state::<RecordingHotkey>() {
        hotkey.stop();
    }
    finish_recording_on_exit(app);
    if let Some(hook) = app.try_state::<MouseHook>() {
        hook.stop();
    }
    if let Some(hook) = app.try_state::<KeyboardHook>() {
        hook.stop();
    }
    if let Some(watcher) = app.try_state::<UiaFocusWatcher>() {
        watcher.stop();
    }
    if let Some(overlay) = app.try_state::<OverlayWindow>() {
        overlay.stop();
    }
    if let Some(guard) = app.try_state::<MenuCaptureGuard>() {
        guard.remove();
    }
}

/// « Arrêter » de la barre d'enregistrement. En Tauri 2, les commandes de l'app restent ouvertes à
/// toutes les fenêtres tant que `app_manifest` n'est pas déclaré : les capabilities ne limitent pas
/// celle-ci. Elle ne risque rien : sans enregistrement en cours, elle ne fait rien, et Wouzz ne
/// charge que ses propres pages.
#[tauri::command]
fn stop_recording(app: tauri::AppHandle) {
    features::tray::stop_recording_from_bar(&app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !is_first_instance() {
        return;
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            window_ready,
            stop_recording,
            mic_warning_kind,
            answer_mic_warning,
            open_microphone_settings,
            onboarding_ready,
            finish_onboarding,
            quit_onboarding,
            mic::start_mic_check,
            mic::stop_mic_check,
            mic::open_mic_settings
        ])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("échec du démarrage de Wouzz");
    app.run(|app, event| {
        match event {
            // Wouzz vit dans la zone de notification, sans fenêtre : fermer la dernière fenêtre de
            // contrôle (fin du compte à rebours ou de la barre) ne doit pas le quitter. Seul
            // « Quitter Wouzz » (code d'arrêt donné) le fait.
            tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            tauri::RunEvent::Exit => stop_features(app),
            _ => {}
        }
    });
}
