// Les entrées du menu de secours de l'icône (clic droit) : leurs identifiants, leurs libellés et
// leur construction. Tout le reste se pilote depuis le panneau.

use tauri::menu::{Menu, MenuItem};
use tauri::{AppHandle, Runtime};

pub(super) const ID_TOGGLE_RECORDING: &str = "toggle_recording";
pub(super) const ID_QUIT: &str = "quit";
const LABEL_START_RECORDING: &str = "Démarrer l'enregistrement";
const LABEL_STOP_RECORDING: &str = "Arrêter l'enregistrement";
const LABEL_QUIT: &str = "Quitter Wouzz";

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
            quit: MenuItem::with_id(app, ID_QUIT, LABEL_QUIT, true, None::<&str>)?,
        })
    }

    pub fn menu(&self, app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
        Menu::with_items(app, &[&self.record, &self.quit])
    }
}

#[cfg(test)]
mod tests {
    use super::recording_label;

    /// Le menu de secours ne garde que « démarrer ou arrêter » : le libellé suit l'état.
    #[test]
    fn recording_entry_flips_between_start_and_stop() {
        assert_eq!(recording_label(false), "Démarrer l'enregistrement");
        assert_eq!(recording_label(true), "Arrêter l'enregistrement");
    }
}
