// Point d'entrée du cœur de Wouzz : assemble les plugins, le calque d'effets et les commandes Tauri.
// Les fonctionnalités (icône, capture, son, transcription…) s'ajoutent ici au fil des user stories.

pub mod features {
    pub mod input;
    pub mod overlay;
    pub mod tray;
}

use features::input::infrastructure::mouse_hook::MouseHook;
use features::overlay::EffectsState;
use features::overlay::domain::ring::Ring;
use features::overlay::infrastructure::overlay_window::OverlayWindow;
use std::sync::mpsc;

use tauri::Manager;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !is_first_instance() {
        return;
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let effects = EffectsState::new();
            // Le calque tourne tant que Wouzz tourne : l'état géré par Tauri le garde en vie.
            // S'il ne démarre pas, Wouzz reste lancé et l'icône prévient le créateur.
            let (click_sender, click_receiver) = mpsc::channel();
            // Sans hook, les clics n'ont pas d'onde mais l'anneau et Wouzz continuent.
            let clicks_available = match MouseHook::start(click_sender) {
                Ok(hook) => {
                    app.manage(hook);
                    true
                }
                Err(reason) => {
                    eprintln!("écoute de la souris indisponible : {reason}");
                    false
                }
            };
            let overlay_available =
                match OverlayWindow::start(Ring::default(), effects.clone(), click_receiver) {
                    Ok(overlay) => {
                        app.manage(overlay);
                        true
                    }
                    Err(reason) => {
                        eprintln!("calque d'effets indisponible : {reason}");
                        false
                    }
                };
            app.manage(effects);
            features::tray::start(app.handle(), overlay_available, clicks_available)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("échec du démarrage de Wouzz");
    app.run(|app, event| {
        // Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, on arrête le hook
        // puis le calque ici.
        if let tauri::RunEvent::Exit = event {
            if let Some(hook) = app.try_state::<MouseHook>() {
                hook.stop();
            }
            if let Some(overlay) = app.try_state::<OverlayWindow>() {
                overlay.stop();
            }
        }
    });
}
