// Les entrées du menu de l'icône : leurs identifiants, leurs libellés et leur construction.

use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::{AppHandle, Runtime};

pub(super) const ID_TOGGLE_RECORDING: &str = "toggle_recording";
pub(super) const ID_TOGGLE_PAUSE: &str = "toggle_pause";
pub(super) const ID_TOGGLE_EFFECTS: &str = "toggle_effects";
pub(super) const ID_TOGGLE_CAMERA_BUBBLE: &str = "toggle_camera_bubble";
pub(super) const ID_TOGGLE_TYPING: &str = "toggle_typing";
pub(super) const ID_TOGGLE_SYSTEM_SOUND: &str = "toggle_system_sound";
pub(super) const ID_TOGGLE_CAPTIONS: &str = "toggle_captions";
pub(super) const ID_QUIT: &str = "quit";
const LABEL_START_RECORDING: &str = "Démarrer l'enregistrement";
const LABEL_STOP_RECORDING: &str = "Arrêter l'enregistrement";
const LABEL_PAUSE_RECORDING: &str = "Mettre en pause";
const LABEL_RESUME_RECORDING: &str = "Reprendre";
const LABEL_CUT_EFFECTS: &str = "Couper les effets";
const LABEL_ENABLE_EFFECTS: &str = "Activer les effets";
const LABEL_CAMERA_BUBBLE: &str = "Bulle caméra";
const LABEL_SYSTEM_SOUND: &str = "Son du PC";
const LABEL_SYSTEM_SOUND_NEXT: &str = "Son du PC (au prochain enregistrement)";
const LABEL_CAPTIONS: &str = "Sous-titres";
const LABEL_SHOW_TYPING: &str = "Afficher aussi la frappe";
const ID_TYPING_WARNING: &str = "typing_warning";
/// Entrée grisée sous la frappe : Wouzz masque les champs de mot de passe qu'il reconnaît, pas ceux
/// d'un terminal ou d'un bureau à distance ; le créateur doit le savoir avant de cocher.
const LABEL_TYPING_WARNING: &str =
    "Décochez avant un mot de passe hors navigateur (terminal, bureau à distance, VM)";
const LABEL_QUIT: &str = "Quitter Wouzz";

/// Libellé de l'entrée qui bascule les effets, selon leur état courant.
pub(super) fn toggle_label(effects_active: bool) -> &'static str {
    if effects_active {
        LABEL_CUT_EFFECTS
    } else {
        LABEL_ENABLE_EFFECTS
    }
}

/// Libellé de la case « Son du PC » : pendant un enregistrement, un changement vaut pour le suivant.
pub(super) fn system_sound_label(is_recording: bool) -> &'static str {
    if is_recording {
        LABEL_SYSTEM_SOUND_NEXT
    } else {
        LABEL_SYSTEM_SOUND
    }
}

/// Libellé de l'entrée qui démarre ou arrête l'enregistrement.
pub(super) fn recording_label(is_recording: bool) -> &'static str {
    if is_recording {
        LABEL_STOP_RECORDING
    } else {
        LABEL_START_RECORDING
    }
}

/// Libellé de l'entrée de pause : « Reprendre » quand la prise est en pause (compte à rebours de
/// reprise compris), « Mettre en pause » sinon.
pub(super) fn pause_label(is_paused: bool) -> &'static str {
    if is_paused {
        LABEL_RESUME_RECORDING
    } else {
        LABEL_PAUSE_RECORDING
    }
}

/// L'état des cases et des libellés au moment où le menu se construit.
pub(super) struct InitialState {
    pub effects_active: bool,
    pub typing_enabled: bool,
    pub system_sound_enabled: bool,
    pub captions_enabled: bool,
}

/// Les entrées du menu ; les premières changent de libellé ou de case pendant la vie de l'app.
pub(super) struct MenuItems<R: Runtime> {
    pub record: MenuItem<R>,
    /// Grisée hors enregistrement : il n'y a rien à mettre en pause.
    pub pause: MenuItem<R>,
    pub effects: MenuItem<R>,
    /// Décochée à chaque lancement : la webcam ne s'allume jamais par surprise.
    pub camera_bubble: CheckMenuItem<R>,
    pub typing: CheckMenuItem<R>,
    pub system_sound: CheckMenuItem<R>,
    pub captions: CheckMenuItem<R>,
    typing_warning: MenuItem<R>,
    quit: MenuItem<R>,
}

impl<R: Runtime> MenuItems<R> {
    pub fn new(app: &AppHandle<R>, initial: &InitialState) -> tauri::Result<Self> {
        let effects_active = initial.effects_active;
        Ok(Self {
            record: MenuItem::with_id(
                app,
                ID_TOGGLE_RECORDING,
                LABEL_START_RECORDING,
                true,
                None::<&str>,
            )?,
            pause: MenuItem::with_id(
                app,
                ID_TOGGLE_PAUSE,
                LABEL_PAUSE_RECORDING,
                false,
                None::<&str>,
            )?,
            effects: MenuItem::with_id(
                app,
                ID_TOGGLE_EFFECTS,
                toggle_label(effects_active),
                true,
                None::<&str>,
            )?,
            camera_bubble: CheckMenuItem::with_id(
                app,
                ID_TOGGLE_CAMERA_BUBBLE,
                LABEL_CAMERA_BUBBLE,
                true,
                false,
                None::<&str>,
            )?,
            typing: CheckMenuItem::with_id(
                app,
                ID_TOGGLE_TYPING,
                LABEL_SHOW_TYPING,
                true,
                initial.typing_enabled,
                None::<&str>,
            )?,
            system_sound: CheckMenuItem::with_id(
                app,
                ID_TOGGLE_SYSTEM_SOUND,
                LABEL_SYSTEM_SOUND,
                true,
                initial.system_sound_enabled,
                None::<&str>,
            )?,
            captions: CheckMenuItem::with_id(
                app,
                ID_TOGGLE_CAPTIONS,
                LABEL_CAPTIONS,
                true,
                initial.captions_enabled,
                None::<&str>,
            )?,
            typing_warning: MenuItem::with_id(
                app,
                ID_TYPING_WARNING,
                LABEL_TYPING_WARNING,
                false,
                None::<&str>,
            )?,
            quit: MenuItem::with_id(app, ID_QUIT, LABEL_QUIT, true, None::<&str>)?,
        })
    }

    pub fn menu(&self, app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
        Menu::with_items(
            app,
            &[
                &self.record,
                &self.pause,
                &self.effects,
                &self.camera_bubble,
                &self.typing,
                &self.typing_warning,
                &self.system_sound,
                &self.captions,
                &self.quit,
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::pause_label;

    #[test]
    fn pause_entry_offers_resume_only_when_paused() {
        assert_eq!(pause_label(false), "Mettre en pause");
        assert_eq!(pause_label(true), "Reprendre");
    }
}
