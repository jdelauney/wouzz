// Point d'entrée du cœur de Wouzz : assemble les plugins et les commandes Tauri.
// Les fonctionnalités (calque, capture, son, transcription…) s'ajoutent ici au fil des user stories.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("échec du démarrage de Wouzz");
}
