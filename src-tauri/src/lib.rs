// Point d'entrée du cœur de Wouzz : assemble les plugins, le calque d'effets et les commandes Tauri.
// Les fonctionnalités (icône, capture, son, transcription…) s'ajoutent ici au fil des user stories.

pub mod features {
    pub mod overlay;
}

use features::overlay::EffectsState;
use features::overlay::domain::ring::Ring;
use features::overlay::infrastructure::overlay_window::OverlayWindow;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let effects = EffectsState::new();
            // Le calque tourne tant que Wouzz tourne : l'état géré par Tauri le garde en vie.
            app.manage(OverlayWindow::start(Ring::default(), effects.clone()));
            app.manage(effects);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("échec du démarrage de Wouzz");
}
