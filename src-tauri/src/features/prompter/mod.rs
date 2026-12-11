// Le prompteur (US-036) : une fenêtre de contrôle où le créateur écrit son texte, puis le lit pendant
// qu'il défile. Le texte et la position de lecture sont gardés dans `%APPDATA%\Wouzz\prompter.json`, les
// préférences (apparence, lecture) dans `prompter-preferences.json`, la place de la fenêtre dans
// `prompter-window.json`. La fenêtre n'apparaît jamais dans une vidéo : protégée de la capture avant
// d'être montrée.

pub mod domain {
    pub mod prompter_appearance;
    pub mod prompter_check;
    pub mod prompter_document;
    pub mod prompter_geometry;
    pub mod prompter_playback;
    pub mod prompter_preferences;
    pub mod prompter_progress;
}

pub mod infrastructure {
    pub mod prompter_commands;
    pub mod prompter_file;
    pub mod prompter_geometry_store;
    pub mod prompter_preferences_store;
    pub mod prompter_store;
    pub mod prompter_window;
}
