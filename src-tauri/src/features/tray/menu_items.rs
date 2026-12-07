// Les entrées du menu de secours de l'icône (clic droit) : leurs identifiants, leurs libellés et
// leur construction. Tout le reste se pilote depuis le panneau.

use tauri::menu::{Menu, MenuItem};
use tauri::{AppHandle, Runtime};

pub(super) const ID_TOGGLE_RECORDING: &str = "toggle_recording";
pub(super) const ID_SETTINGS: &str = "settings";
pub(super) const ID_QUIT: &str = "quit";
const LABEL_START_RECORDING: &str = "Enregistrer";
const LABEL_STOP_RECORDING: &str = "Arrêter";
const LABEL_SETTINGS: &str = "Réglages";
const LABEL_QUIT: &str = "Quitter";

/// Libellé de l'entrée qui démarre ou arrête l'enregistrement.
pub(super) fn recording_label(is_recording: bool) -> &'static str {
    if is_recording {
        LABEL_STOP_RECORDING
    } else {
        LABEL_START_RECORDING
    }
}

/// Les entrées du menu ; la première change de libellé pendant la vie de l'app.
pub(super) struct MenuItems<R: Runtime> {
    pub record: MenuItem<R>,
    settings: MenuItem<R>,
    quit: MenuItem<R>,
}

impl<R: Runtime> MenuItems<R> {
    pub fn new(app: &AppHandle<R>) -> tauri::Result<Self> {
        Ok(Self {
            record: MenuItem::with_id(
                app,
                ID_TOGGLE_RECORDING,
                LABEL_START_RECORDING,
                true,
                None::<&str>,
            )?,
            settings: MenuItem::with_id(app, ID_SETTINGS, LABEL_SETTINGS, true, None::<&str>)?,
            quit: MenuItem::with_id(app, ID_QUIT, LABEL_QUIT, true, None::<&str>)?,
        })
    }

    pub fn menu(&self, app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
        Menu::with_items(app, &[&self.record, &self.settings, &self.quit])
    }
}

#[cfg(test)]
mod tests {
    use super::{LABEL_QUIT, LABEL_SETTINGS, recording_label};

    /// Le menu de secours ne garde que « Enregistrer ou Arrêter » : le libellé suit l'état.
    #[test]
    fn recording_entry_flips_between_start_and_stop() {
        assert_eq!(recording_label(false), "Enregistrer");
        assert_eq!(recording_label(true), "Arrêter");
    }

    /// Le menu de secours propose « Quitter », comme la spec de US-027 (§ 5).
    #[test]
    fn quit_entry_uses_the_spec_label() {
        assert_eq!(LABEL_QUIT, "Quitter");
    }

    /// « Réglages » s'ajoute au menu de secours, juste avant « Quitter ».
    #[test]
    fn settings_entry_uses_the_spec_label() {
        assert_eq!(LABEL_SETTINGS, "Réglages");
    }
}
