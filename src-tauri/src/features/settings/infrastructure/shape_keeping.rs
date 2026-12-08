// La forme d'annotation choisie aux touches 1 à 6 : au relâchement du raccourci, le calque prévient, et
// ce fichier la garde dans `settings.json`, met à jour le « (modifié) » du préréglage actif et dit aux
// Réglages de relire leurs valeurs. Appelé sur un fil à part (jamais le calque, jamais le hook clavier,
// jamais le fil principal) : il écrit sur le disque. Pas de contrôle « enregistrement en cours » : ce
// n'est pas la page qui règle, c'est le créateur qui dessine, et cela doit marcher en direct.

use tauri::{AppHandle, Emitter, Manager};

use super::preset_commands::{EVENT_PRESETS_CHANGED, live_settings};
use super::settings_window::SETTINGS_LABEL;
use crate::features::settings::SettingsService;
use crate::features::settings::preset_service::PresetService;

pub fn keep_chosen_shape(app: &AppHandle) {
    let settings = app.state::<SettingsService>();
    if let Err(error) = settings.save_appearance() {
        eprintln!("réglages : forme d'annotation non gardée : {error}");
    }
    app.state::<PresetService>()
        .keep_modified_flag(&settings, &live_settings(app));
    // La page des Réglages, si elle est ouverte, relit la forme et le « (modifié) ».
    let _ = app.emit_to(SETTINGS_LABEL, EVENT_PRESETS_CHANGED, ());
}
