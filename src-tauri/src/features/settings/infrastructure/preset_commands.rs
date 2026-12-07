// Les commandes de la rubrique « Préréglages » des Réglages : lire la liste, enregistrer les réglages du
// moment sous un nom. Comme les autres commandes des Réglages, elles n'obéissent qu'à la fenêtre `settings`,
// et l'enregistrement est refusé pendant un enregistrement vidéo. Le cœur est la seule source : il
// contrôle le nom (longueur, caractères, unicité) et la limite ; le contenu est lu dans les états
// partagés, la page n'envoie que le nom. Commandes asynchrones : jamais sur le fil principal.

use serde::Serialize;
use tauri::{AppHandle, State};

use super::appearance_commands::ensure_allowed;
use super::settings_window::SETTINGS_LABEL;
use crate::features::captions::CaptionOption;
use crate::features::overlay::{Effect, EffectsState};
use crate::features::recording::{RecordingService, SystemSoundOption};
use crate::features::settings::SettingsService;
use crate::features::settings::domain::preset_book::{EffectSwitches, MAX_PRESETS, PresetContent};
use crate::features::settings::preset_service::PresetService;
use crate::features::tray::publish_panel;

const NOT_ALLOWED: &str = "Réglage refusé.";

/// Ce que la page reçoit : les noms (« Tutoriel » d'abord), le préréglage actif et la limite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PresetsView {
    pub names: Vec<String>,
    pub active: String,
    pub max: usize,
}

fn view_of(presets: &PresetService, settings: &SettingsService) -> PresetsView {
    PresetsView {
        names: presets.names(),
        active: settings.active_preset().name.to_string(),
        max: MAX_PRESETS,
    }
}

/// La liste et le préréglage actif, à l'ouverture de la rubrique.
#[tauri::command]
pub async fn presets_view(
    window: tauri::Window,
    presets: State<'_, PresetService>,
    settings: State<'_, SettingsService>,
) -> Result<PresetsView, String> {
    if window.label() != SETTINGS_LABEL {
        return Err(NOT_ALLOWED.to_string());
    }
    Ok(view_of(&presets, &settings))
}

/// Enregistre les réglages du moment sous ce nom, puis prévient le panneau. Le message d'un refus est
/// celui du cœur, sans détail technique.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // chaque état partagé est un paramètre injecté par Tauri
pub async fn save_preset(
    window: tauri::Window,
    app: AppHandle,
    name: String,
    presets: State<'_, PresetService>,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
    effects: State<'_, EffectsState>,
    system_sound: State<'_, SystemSoundOption>,
    captions: State<'_, CaptionOption>,
) -> Result<PresetsView, String> {
    ensure_allowed(&window, &recording)?;
    let content = PresetContent {
        effects: EffectSwitches {
            ring: effects.is_switch_on(Effect::Ring),
            click_effects: effects.is_switch_on(Effect::ClickEffects),
            key_display: effects.is_switch_on(Effect::KeyDisplay),
            spotlight: effects.is_switch_on(Effect::Spotlight),
            camera: effects.is_switch_on(Effect::Camera),
        },
        appearance: settings.appearance_state().current(),
        system_sound: system_sound.is_enabled(),
        captions: captions.is_enabled(),
    };
    presets
        .create(&name, content)
        .map_err(|error| error.message().to_string())?;
    publish_panel(&app);
    Ok(view_of(&presets, &settings))
}
