// Ce que le panneau lit à l'instant de l'appel : l'état des cases, des micros et des préréglages. Lecture
// seulement, sans attente ni disque, car ce fil est le fil principal.

use tauri::{Manager, Runtime};

use super::super::MenuControls;
use super::super::panel_state::{PanelSnapshot, PanelView};
use crate::features::overlay::Effect;
use crate::features::settings::SettingsService;
use crate::features::settings::preset_service::PresetService;

impl<R: Runtime> MenuControls<R> {
    /// L'état lu à l'instant de l'appel (`PanelDeps::view`).
    pub(super) fn panel_view(&self) -> PanelView {
        // Lecture sans attente : ce fil ne doit pas attendre un démarrage ou un arrêt en cours.
        let recording = self.service.recording_flags_now();
        let state = self.microphone.state();
        PanelView {
            snapshot: PanelSnapshot {
                effects_active: self.effects.is_active(),
                ring_enabled: self.effects.is_switch_on(Effect::Ring),
                click_effects_enabled: self.effects.is_switch_on(Effect::ClickEffects),
                key_display_enabled: self.effects.is_switch_on(Effect::KeyDisplay),
                spotlight_enabled: self.effects.is_switch_on(Effect::Spotlight),
                is_recording: recording.is_recording,
                is_paused: recording.is_paused,
                typing_enabled: self.typing.is_enabled(),
                system_sound_enabled: self.system_sound.is_enabled(),
                captions_enabled: self.captions.is_enabled(),
                camera_enabled: self.camera.is_switch_on(),
            },
            camera_busy: self.camera.is_busy(),
            // Copies : la liste est énumérée ailleurs, ce fil ne parle jamais à WASAPI.
            microphones: state.devices.clone(),
            microphones_loaded: state.is_loaded,
            microphone_id: state.choice.id().map(str::to_owned),
            microphone_name: state.choice.entry().map(|entry| entry.name.clone()),
            microphone_missing: state.is_choice_missing(),
            // Lectures brèves, sans disque : ce fil est le fil principal.
            presets: self.app.state::<PresetService>().names(),
            active_preset: self.app.state::<SettingsService>().active_preset_name(),
            preset_modified: self.is_preset_modified(),
        }
    }
}
