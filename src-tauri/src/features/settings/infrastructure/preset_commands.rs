// Les commandes de la rubrique « Préréglages » des Réglages : lire la liste, enregistrer les réglages du
// moment sous un nom, choisir un préréglage, mettre à jour le préréglage actif. Comme les autres commandes des Réglages, elles n'obéissent qu'à la fenêtre `settings`,
// et l'enregistrement est refusé pendant un enregistrement vidéo. Le cœur est la seule source : il
// contrôle le nom (longueur, caractères, unicité) et la limite ; le contenu est lu dans les états
// partagés, la page n'envoie que le nom. Commandes asynchrones : jamais sur le fil principal.

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use super::appearance_commands::ensure_allowed;
use super::settings_window::SETTINGS_LABEL;
use crate::features::captions::CaptionOption;
use crate::features::overlay::EffectsState;
use crate::features::recording::{RecordingService, SystemSoundOption};
use crate::features::settings::SettingsService;
use crate::features::settings::domain::preset_book::MAX_PRESETS;
use crate::features::settings::domain::presets::TUTORIAL_PRESET_NAME;
use crate::features::settings::preset_live::LiveSettings;
use crate::features::settings::preset_service::PresetService;
use crate::features::tray::{choose_preset as choose_preset_in_app, publish_panel};

const NOT_ALLOWED: &str = "Réglage refusé.";
const UNKNOWN_PRESET: &str = "Ce préréglage n'existe plus.";
/// Événement reçu par la fenêtre `settings` quand un préréglage est choisi (d'où que ce soit) ou mis à
/// jour : la liste et les valeurs affichées sont à relire.
pub const EVENT_PRESETS_CHANGED: &str = "settings-presets-changed";

/// Ce que la page reçoit : les noms (« Tutoriel » d'abord), le préréglage actif, s'il est « modifié », et la limite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PresetsView {
    pub names: Vec<String>,
    pub active: String,
    pub modified: bool,
    pub max: usize,
}

/// Les états partagés qu'un préréglage règle, lus dans l'état de l'app.
pub fn live_settings(app: &AppHandle) -> LiveSettings {
    LiveSettings {
        effects: app.state::<EffectsState>().inner().clone(),
        system_sound: app.state::<SystemSoundOption>().inner().clone(),
        captions: app.state::<CaptionOption>().inner().clone(),
        appearance: app.state::<SettingsService>().appearance_state(),
    }
}

fn view_of(app: &AppHandle) -> PresetsView {
    let presets = app.state::<PresetService>();
    let settings = app.state::<SettingsService>();
    PresetsView {
        names: presets.names(),
        active: settings.active_preset_name(),
        modified: presets.is_modified(&live_settings(app)),
        max: MAX_PRESETS,
    }
}

/// La liste et le préréglage actif, à l'ouverture de la rubrique.
#[tauri::command]
pub async fn presets_view(window: tauri::Window, app: AppHandle) -> Result<PresetsView, String> {
    if window.label() != SETTINGS_LABEL {
        return Err(NOT_ALLOWED.to_string());
    }
    Ok(view_of(&app))
}

/// Enregistre les réglages du moment sous ce nom (le préréglage créé devient actif), puis prévient le panneau. Le message d'un refus est
/// celui du cœur, sans détail technique.
#[tauri::command]
pub async fn save_preset(
    window: tauri::Window,
    app: AppHandle,
    name: String,
    presets: State<'_, PresetService>,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<PresetsView, String> {
    ensure_allowed(&window, &recording)?;
    presets
        .create_and_activate(&name, &settings, &live_settings(&app))
        .map_err(|error| error.message().to_string())?;
    publish_panel(&app);
    Ok(view_of(&app))
}

/// Choisit un préréglage dans la liste des Réglages : même chemin que la liste du panneau. Permis pendant un
/// enregistrement (les Réglages sont alors fermés, mais le cœur ne s'y fie pas : le choix ne touche ni la
/// caméra utilisée ni le dossier des vidéos).
#[tauri::command]
pub async fn choose_preset(
    window: tauri::Window,
    app: AppHandle,
    name: String,
) -> Result<PresetsView, String> {
    if window.label() != SETTINGS_LABEL {
        return Err(NOT_ALLOWED.to_string());
    }
    if !choose_preset_in_app(&app, &name) {
        return Err(UNKNOWN_PRESET.to_string());
    }
    Ok(view_of(&app))
}

/// « Mettre à jour » : les réglages du moment remplacent ceux du préréglage actif, « (modifié) » disparaît.
/// Refusé pour « Tutoriel » et pendant un enregistrement.
#[tauri::command]
pub async fn update_preset(
    window: tauri::Window,
    app: AppHandle,
    presets: State<'_, PresetService>,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<PresetsView, String> {
    ensure_allowed(&window, &recording)?;
    presets
        .update_active(&settings, &live_settings(&app))
        .map_err(|error| error.message().to_string())?;
    publish_panel(&app);
    Ok(view_of(&app))
}

/// Renomme un préréglage du créateur (mêmes règles de nom qu'à la création), puis prévient le panneau.
/// Refusé pour « Tutoriel » et pendant un enregistrement. Le préréglage actif renommé reste actif.
#[tauri::command]
pub async fn rename_preset(
    window: tauri::Window,
    app: AppHandle,
    name: String,
    new_name: String,
    presets: State<'_, PresetService>,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<PresetsView, String> {
    ensure_allowed(&window, &recording)?;
    presets
        .rename(&name, &new_name, &settings)
        .map_err(|error| error.message().to_string())?;
    publish_panel(&app);
    Ok(view_of(&app))
}

/// Supprime un préréglage du créateur (la page demande la confirmation avant). Supprimer le préréglage
/// actif rend « Tutoriel » actif, par le même chemin que son choix : ses valeurs sont posées, sans
/// « (modifié) ». Refusé pour « Tutoriel » et pendant un enregistrement (comme la création : supprimer
/// l'actif changerait les effets de la vidéo en cours).
#[tauri::command]
pub async fn delete_preset(
    window: tauri::Window,
    app: AppHandle,
    name: String,
    presets: State<'_, PresetService>,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<PresetsView, String> {
    ensure_allowed(&window, &recording)?;
    let was_active = presets
        .delete(&name, &settings)
        .map_err(|error| error.message().to_string())?;
    if was_active {
        choose_preset_in_app(&app, TUTORIAL_PRESET_NAME);
    }
    publish_panel(&app);
    Ok(view_of(&app))
}
