// Point d'entrée du cœur de Wouzz : assemble les plugins, le calque d'effets et les commandes Tauri.
// Les fonctionnalités (icône, capture, son, transcription…) s'ajoutent ici au fil des user stories.

pub mod features {
    pub mod overlay;
    pub mod tray;
}

use features::overlay::EffectsState;
use features::overlay::domain::ring::Ring;
use features::overlay::infrastructure::overlay_window::OverlayWindow;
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
    created.is_ok() && !already_exists
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !is_first_instance() {
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let effects = EffectsState::new();
            // Le calque tourne tant que Wouzz tourne : l'état géré par Tauri le garde en vie.
            app.manage(OverlayWindow::start(Ring::default(), effects.clone()));
            app.manage(effects);
            features::tray::start(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("échec du démarrage de Wouzz");
}
