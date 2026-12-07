// Le choix d'un préréglage, depuis la liste du panneau ou celle des Réglages : un seul chemin. Le cœur pose
// les interrupteurs, l'apparence, le son du PC et les sous-titres (`PresetService::choose`), puis suit la
// bulle caméra sur un fil à part (sa fenêtre bloque le fil qui la crée) et publie l'instantané. Les
// commandes sont asynchrones : le choix écrit `settings.json`, il ne passe jamais par le fil principal.
// Le choix est permis pendant un enregistrement, comme les interrupteurs : le calque relit tout à
// l'image suivante. La caméra utilisée et le dossier des vidéos ne font pas partie d'un préréglage.

use tauri::{AppHandle, Emitter, Manager, Runtime, Wry};

use super::MenuControls;
use super::panel_state::PanelController;
use super::panel_toggles::{Publish, run_camera_action};
use super::panel_window::PANEL_LABEL;
use crate::features::camera::CameraBubble;
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::appearance_commands::apply_bubble_look;
use crate::features::settings::infrastructure::preset_commands::EVENT_PRESETS_CHANGED;
use crate::features::settings::infrastructure::settings_window::SETTINGS_LABEL;
use crate::features::settings::preset_live::LiveSettings;
use crate::features::settings::preset_service::PresetService;

const NOT_ALLOWED: &str = "action refusée";
const UNKNOWN_PRESET: &str = "Ce préréglage n'existe plus.";

impl PanelController {
    /// Choisit un préréglage puis publie l'état réel (aussi quand le nom n'existe plus : le panneau se recale).
    pub(super) fn choose_preset(&self, name: &str) -> bool {
        let is_found = self.deps.apply_preset(name, self.publisher());
        self.publish();
        is_found
    }
}

impl<R: Runtime> MenuControls<R> {
    /// Les états partagés qu'un préréglage règle.
    pub(super) fn live_settings(&self) -> LiveSettings {
        LiveSettings {
            effects: self.effects.clone(),
            system_sound: self.system_sound.clone(),
            captions: self.captions.clone(),
            appearance: self.app.state::<SettingsService>().appearance_state(),
        }
    }

    /// Au lancement : les réglages en vie deviennent la référence du préréglage actif.
    pub(super) fn begin_presets(&self) {
        self.app
            .state::<PresetService>()
            .begin(&self.app.state::<SettingsService>(), &self.live_settings());
    }

    /// « (modifié) » : des réglages ont changé depuis le choix du préréglage actif. Lecture brève, sans disque.
    pub(super) fn is_preset_modified(&self) -> bool {
        self.app
            .state::<PresetService>()
            .is_modified(&self.live_settings())
    }
}

impl MenuControls<Wry> {
    /// Applique le préréglage de ce nom ; `false` s'il n'existe pas.
    pub(super) fn choose_preset_named(&self, name: &str, publish: Publish) -> bool {
        let presets = self.app.state::<PresetService>();
        let settings = self.app.state::<SettingsService>();
        let live = self.live_settings();
        let shape_before = live.appearance.current().camera;
        let can_enable_captions = self.captions_model.is_model_present();
        let Some(content) = presets.choose(name, &settings, &live, can_enable_captions) else {
            return false;
        };
        if live.appearance.current().camera != shape_before {
            apply_bubble_look(&self.camera);
        }
        follow_camera(&self.app, &self.camera, content.effects.camera, publish);
        tell_settings_presets_changed(&self.app);
        true
    }
}

/// Les Réglages ouverts relisent leur rubrique « Préréglages » (« (modifié) », « Mettre à jour »). Émettre
/// un événement est léger : à appeler depuis le fil de l'action, sans rien de lourd ici.
pub(super) fn tell_settings_presets_changed<R: Runtime>(app: &AppHandle<R>) {
    let _ = app.emit_to(SETTINGS_LABEL, EVENT_PRESETS_CHANGED, ());
}

/// La bulle s'est fermée d'elle-même (webcam absente ou refusée) : son interrupteur, déjà remis sur coupé,
/// redevient « non touché » à sa position réelle, sans déplacer le préréglage. Le créateur n'a rien changé,
/// donc rien n'est signalé.
pub(super) fn settle_camera_after_problem<R: Runtime>(app: &AppHandle<R>) {
    if let Some(camera) = app.try_state::<CameraBubble>() {
        app.state::<PresetService>()
            .settle_camera_switch(camera.is_switch_on());
    }
    tell_settings_presets_changed(app);
}

/// La bulle caméra suit le préréglage : l'interrupteur change aussitôt, la fenêtre et la webcam suivent
/// sur un fil à part. Une ouverture ou fermeture déjà en cours n'est pas doublée. La référence du
/// « (modifié) » ne la compte plus tant qu'elle n'est pas touchée : elle prend sa position réelle, tout de
/// suite si elle ne bouge pas, et à la fin de son action sinon.
fn follow_camera(app: &AppHandle<Wry>, camera: &CameraBubble, wanted: bool, publish: Publish) {
    if !camera.is_busy() && camera.is_switch_on() != wanted {
        camera.toggle_switch();
        let app = app.clone();
        run_camera_action(camera, publish, move |bubble| {
            bubble.sync_with_effects();
            app.state::<PresetService>()
                .settle_camera_switch(bubble.is_switch_on());
        });
    }
    app.state::<PresetService>()
        .settle_camera_switch(camera.is_switch_on());
}

/// Choisit un préréglage depuis un autre endroit que le panneau (la liste des Réglages) ; `false` si le
/// nom n'existe pas.
pub fn choose_preset<R: Runtime>(app: &AppHandle<R>, name: &str) -> bool {
    app.try_state::<PanelController>()
        .is_some_and(|controller| controller.choose_preset(name))
}

/// Le préréglage choisi dans la liste déroulante du panneau. Refusé si la demande ne vient pas de la
/// fenêtre `panel` ; un nom inconnu est refusé par le cœur, qui republie alors l'état réel.
#[tauri::command]
pub async fn panel_choose_preset(
    window: tauri::Window,
    app: AppHandle,
    name: String,
) -> Result<(), String> {
    if window.label() != PANEL_LABEL {
        return Err(NOT_ALLOWED.to_string());
    }
    if choose_preset(&app, &name) {
        Ok(())
    } else {
        Err(UNKNOWN_PRESET.to_string())
    }
}
