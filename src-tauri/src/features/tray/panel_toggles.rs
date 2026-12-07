// Les cases du panneau de l'icône, et le port qui les réalise. Chaque case change l'état de sa
// fonction, puis le contrôleur publie l'instantané : le panneau montre toujours l'état réel du cœur
// (une case qui n'a pas pu changer se recale d'elle-même). Le travail qui dure (bulle caméra, demande
// du modèle des sous-titres) part sur un fil à part, et publie à sa fin par le `Publish` reçu.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;

use tauri::{AppHandle, Manager, Runtime, Wry};

use super::MenuControls;
use super::panel_state::{self, PanelController, PanelSnapshot, PanelView};
use super::panel_window::PANEL_LABEL;
use super::recording_actions::{RecordingOp, quit_wouzz, run_op, update_tray};
use crate::features::camera::CameraBubble;
use crate::features::captions::CaptionOption;
use crate::features::captions::infrastructure::model_window::{CaptionModelWindow, ModelOrigin};
use crate::features::overlay::Effect;
use crate::features::recording::{ScreenTarget, StopAction, ToggleOutcome};
use crate::features::settings::SettingsService;
use crate::features::settings::preset_service::PresetService;

/// Ce qu'un travail en cours publie à sa fin ; il vit sur un autre fil, d'où l'`Arc`.
pub(super) type Publish = Arc<dyn Fn() + Send + Sync>;

/// Ce que le panneau lit et ce qu'il change. Le réel est `MenuControls` ; les tests le remplacent
/// par de fausses dépendances (voir `panel_tests`).
pub(super) trait PanelDeps: Send + Sync {
    /// L'état lu à l'instant de l'appel.
    fn view(&self) -> PanelView;
    fn camera_busy(&self) -> bool;
    /// Coupe ou remet les effets ; la bulle caméra suit. `publish` sert à la fin de son travail.
    fn toggle_effects(&self, publish: Publish);
    /// Coupe ou rétablit un effet, sans toucher au général ni aux autres effets.
    fn toggle_effect(&self, effect: Effect);
    fn toggle_typing(&self);
    fn toggle_system_sound(&self);
    /// `publish` sert à la fin de la demande de modèle, si elle est nécessaire.
    fn toggle_captions(&self, publish: Publish);
    fn toggle_camera(&self, publish: Publish);
    /// Applique le micro choisi (`None` : le défaut de Windows) et le garde dans les réglages ;
    /// `false` si le choix est refusé (identifiant absent de la liste en cours).
    fn choose_microphone(&self, id: Option<&str>) -> bool;
    /// Relit la liste des micros sur un fil à part ; `publish` part quand elle est à jour.
    fn refresh_microphones(&self, publish: Publish);
    /// Panneau ouvert : la jauge du micro choisi et la liste relue chaque seconde, sur un fil à part.
    fn start_microphone_watch(&self, publish: Publish);
    /// Panneau caché : jauge et relecture s'arrêtent (ne bloque jamais).
    fn stop_microphone_watch(&self);
    /// Si le panneau est ouvert, il se ferme et rend l'écran retenu à l'ouverture ; sinon `None`.
    fn close_panel_for_recording(&self) -> Option<Option<ScreenTarget>>;
    /// Ouvre les Réglages (sur un fil à part) ou ramène ceux qui sont ouverts ; ne bloque jamais.
    fn open_settings(&self);
    /// Ferme les Réglages s'ils sont ouverts : un enregistrement démarre.
    fn close_settings(&self);
    fn run_recording(&self, op: RecordingOp) -> ToggleOutcome;
    fn refresh_tray(&self, outcome: &ToggleOutcome);
    fn watch_recording(&self, stop: StopAction);
    fn quit(&self);
    /// Applique le préréglage de ce nom (interrupteurs, apparence, son du PC, sous-titres, bulle caméra) ;
    /// `false` si le nom n'existe pas. `publish` sert à la fin du travail de la bulle caméra.
    fn apply_preset(&self, name: &str, publish: Publish) -> bool;
}

// Concret (`Wry`) : la fenêtre du panneau (`PanelWindow`) est typée pour l'exécution Wry.
impl PanelDeps for MenuControls<Wry> {
    fn view(&self) -> PanelView {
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

    fn camera_busy(&self) -> bool {
        self.camera.is_busy()
    }

    fn toggle_effects(&self, publish: Publish) {
        self.effects.toggle();
        run_camera_action(&self.camera, publish, CameraBubble::sync_with_effects);
    }

    fn toggle_effect(&self, effect: Effect) {
        self.effects.toggle_switch(effect);
    }

    fn toggle_typing(&self) {
        self.typing.toggle();
    }

    fn toggle_system_sound(&self) {
        self.system_sound.toggle();
    }

    fn toggle_captions(&self, publish: Publish) {
        if self.captions.is_enabled() || self.captions_model.is_model_present() {
            let is_enabled = self.captions.toggle();
            save_captions(&self.app, is_enabled, &publish);
            return;
        }
        // Première coche, modèle absent : la case reste décochée, la fenêtre annonce le téléchargement.
        save_captions(&self.app, false, &publish);
        ask_captions_model(
            self.app.clone(),
            self.captions_model.clone(),
            self.captions.clone(),
            publish,
        );
    }

    fn toggle_camera(&self, publish: Publish) {
        // L'interrupteur change tout de suite (atomique) ; la fenêtre et la webcam suivent sur un fil à part.
        self.camera.toggle_switch();
        run_camera_action(&self.camera, publish, CameraBubble::sync_with_effects);
    }

    fn choose_microphone(&self, id: Option<&str>) -> bool {
        self.pick_microphone(id)
    }

    fn refresh_microphones(&self, publish: Publish) {
        self.read_microphones(publish);
    }

    fn start_microphone_watch(&self, publish: Publish) {
        self.watch_microphones(publish);
    }

    fn stop_microphone_watch(&self) {
        self.mic_watch.stop();
    }

    fn close_panel_for_recording(&self) -> Option<Option<ScreenTarget>> {
        let webview = self.app.get_webview_window(PANEL_LABEL)?;
        if !webview.is_visible().unwrap_or(false) {
            return None;
        }
        // L'écran est celui retenu à l'ouverture : le curseur était alors sur l'écran de travail.
        let screen = self.panel.opened_screen();
        self.panel.hide(&webview);
        Some(screen)
    }

    fn open_settings(&self) {
        self.settings.open();
    }

    fn close_settings(&self) {
        self.settings.close();
    }

    fn run_recording(&self, op: RecordingOp) -> ToggleOutcome {
        run_op(&self.service, op)
    }

    fn refresh_tray(&self, outcome: &ToggleOutcome) {
        update_tray(self, outcome);
    }

    fn watch_recording(&self, stop: StopAction) {
        self.service.watch(stop);
    }

    fn quit(&self) {
        quit_wouzz(&self.app, &self.service);
    }

    fn apply_preset(&self, name: &str, publish: Publish) -> bool {
        self.choose_preset_named(name, publish)
    }
}

impl PanelController {
    /// Coupe ou remet les effets ; la bulle caméra suit.
    pub(super) fn toggle_effects(&self) {
        self.deps.toggle_effects(self.publisher());
        self.publish();
    }

    /// Coupe ou rétablit un effet : le calque le lit à la prochaine image, vidéo en cours comprise.
    pub(super) fn toggle_effect(&self, effect: Effect) {
        self.deps.toggle_effect(effect);
        self.publish();
    }

    /// Active ou coupe « Afficher la frappe » (en mémoire seulement : décochée à chaque lancement).
    pub(super) fn toggle_typing(&self) {
        self.deps.toggle_typing();
        self.publish();
    }

    /// Coche ou décoche le son du PC : lu au démarrage de l'enregistrement suivant.
    pub(super) fn toggle_system_sound(&self) {
        self.deps.toggle_system_sound();
        self.publish();
    }

    /// Coche ou décoche « Sous-titres », gardée dans les réglages pour le prochain lancement.
    pub(super) fn toggle_captions(&self) {
        self.deps.toggle_captions(self.publisher());
        self.publish();
    }

    /// Allume ou éteint la bulle caméra (son interrupteur « Bulle caméra »). Ignorée pendant qu'une ouverture ou fermeture est en cours
    /// (l'interrupteur est alors désactivé dans la page).
    pub(super) fn toggle_camera_bubble(&self) {
        if self.deps.camera_busy() {
            return;
        }
        self.deps.toggle_camera(self.publisher());
        self.publish();
    }

    /// « Réglages » : la fenêtre s'ouvre sur un fil à part ; le panneau, lui, se ferme en perdant le focus.
    pub(super) fn open_settings(&self) {
        self.deps.open_settings();
    }

    /// « Enregistrer » ou « Arrêter » : le panneau se ferme aussitôt. Un second clic parti avant la
    /// fermeture trouve le panneau caché et est ignoré : un seul enregistrement, jamais un arrêt par erreur.
    pub(super) fn toggle_recording(&self) {
        let Some(screen) = self.deps.close_panel_for_recording() else {
            return;
        };
        self.recording_later(RecordingOp::ToggleOn(screen));
    }
}

/// Créer la WebView2 de la bulle bloque le fil qui la crée : le travail part sur un fil à part. La
/// marque « occupée » est posée ici, sur le fil principal, avant ce fil ; elle tombe avant la
/// publication de fin.
pub(super) fn run_camera_action(
    camera: &CameraBubble,
    publish: Publish,
    action: impl FnOnce(&CameraBubble) + Send + 'static,
) {
    let worker = camera.clone();
    let busy = worker.begin_action();
    publish();
    thread::spawn(move || {
        // Déclaré en premier, donc rendu en dernier : la publication part après la chute de la marque
        // « occupée », y compris si l'action panique (sinon l'interrupteur resterait désactivé).
        let _published_at_end = PublishAtEnd(publish);
        let _busy = busy;
        action(&worker);
    });
}

/// Publie le panneau quand il tombe : fin normale de l'action de la bulle, ou panique.
struct PublishAtEnd(Publish);

impl Drop for PublishAtEnd {
    fn drop(&mut self) {
        (self.0)();
    }
}

/// Garde l'état de la case « Sous-titres » dans les réglages, puis le montre au panneau.
fn save_captions<R: Runtime>(app: &AppHandle<R>, is_enabled: bool, publish: &Publish) {
    if app
        .state::<SettingsService>()
        .save_captions_enabled(is_enabled)
        .is_err()
    {
        eprintln!("Réglages : la case « Sous-titres » n'a pas pu être gardée");
    }
    publish();
}

/// Demande le téléchargement du modèle ; la case ne se coche qu'une fois le modèle posé. La fenêtre
/// bloque le fil qui l'ouvre (WebView2) : elle s'ouvre donc sur un fil à part.
fn ask_captions_model<R: Runtime>(
    app: AppHandle<R>,
    model: CaptionModelWindow,
    captions: CaptionOption,
    publish: Publish,
) {
    thread::spawn(move || {
        // Pas de fin à abandonner ici : le drapeau reste baissé, rien ne l'abandonne.
        if !model.ask(ModelOrigin::Checkbox, &AtomicBool::new(false)) {
            return;
        }
        captions.set(true);
        save_captions(&app, true, &publish);
    });
}

/// La bulle s'est fermée d'elle-même (webcam absente, occupée ou refusée) : son interrupteur se coupe.
pub fn refresh_camera_switch<R: Runtime>(app: &AppHandle<R>) {
    panel_state::publish(app);
}
