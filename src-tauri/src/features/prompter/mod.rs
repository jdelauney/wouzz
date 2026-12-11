// Le prompteur (US-036) : une fenêtre de contrôle où le créateur écrit son texte, puis le lit pendant
// qu'il défile. Le texte, la vitesse et la taille sont gardés dans `%APPDATA%\Wouzz\prompter.json`.
// La fenêtre n'apparaît jamais dans une vidéo : protégée de la capture avant d'être montrée.

pub mod domain {
    pub mod prompter_document;
}

pub mod infrastructure {
    pub mod prompter_store;
    pub mod prompter_window;
}
