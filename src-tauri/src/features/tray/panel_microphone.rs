// Le volet micro du panneau : le micro choisi (gardé dans les réglages, lu au prochain enregistrement),
// la liste des micros relue sur un fil à part, et la jauge du micro pendant que le panneau est ouvert.
// `panel_toggles` branche ces méthodes sur le port `PanelDeps` ; le choix ne touche jamais l'enregistrement en cours.

use std::sync::Arc;
use std::thread;

use tauri::{Emitter, Manager, Wry};

use super::MenuControls;
use super::panel_mic_watch::MicWatchParts;
use super::panel_state::{EVENT_MIC_LEVEL, PanelController};
use super::panel_toggles::Publish;
use super::panel_window::PANEL_LABEL;
use crate::features::settings::SettingsService;

impl PanelController {
    /// Le micro choisi dans la liste : lu au démarrage du prochain enregistrement, jamais pendant celui
    /// en cours. Un choix refusé (liste périmée) relit la liste ; l'état réel est republié dans les deux cas.
    pub(super) fn choose_microphone(&self, id: Option<&str>) {
        if !self.deps.choose_microphone(id) {
            self.deps.refresh_microphones(self.publisher());
        }
        self.publish();
    }

    /// Le panneau s'ouvre : jauge et liste à jour tant qu'il reste ouvert.
    pub(super) fn start_microphone_watch(&self) {
        self.deps.start_microphone_watch(self.publisher());
    }

    /// Le panneau se cache : tout s'arrête.
    pub(super) fn stop_microphone_watch(&self) {
        self.deps.stop_microphone_watch();
    }
}

impl MenuControls<Wry> {
    /// Applique le micro choisi (`None` : le défaut de Windows) et le garde dans les réglages ;
    /// `false` si le choix est refusé (identifiant absent de la liste en cours).
    pub(super) fn pick_microphone(&self, id: Option<&str>) -> bool {
        let Ok(choice) = self.microphone.choose(id) else {
            return false;
        };
        let saved = self
            .app
            .state::<SettingsService>()
            .save_microphone(choice.entry().cloned());
        if saved.is_err() {
            eprintln!("Réglages : le micro choisi n'a pas pu être gardé");
        }
        true
    }

    /// Relit la liste des micros, puis publie le panneau.
    pub(super) fn read_microphones(&self, publish: Publish) {
        let option = self.microphone.clone();
        let list = Arc::clone(&self.microphone_list);
        // L'énumération WASAPI (COM) peut durer : jamais sur le fil principal.
        thread::spawn(move || {
            option.replace_devices(list.list());
            publish();
        });
    }

    /// Lance la jauge et la relecture de la liste tant que le panneau est ouvert.
    pub(super) fn watch_microphones(&self, publish: Publish) {
        let app = self.app.clone();
        let service = self.service.clone();
        self.mic_watch.start(MicWatchParts {
            option: self.microphone.clone(),
            list: Arc::clone(&self.microphone_list),
            publish,
            is_microphone_in_use: Arc::new(move || service.is_using_microphone()),
            // Un événement léger vers la seule fenêtre du panneau (20 par seconde, un nombre).
            send_level: Arc::new(move |level| {
                let _ = app.emit_to(PANEL_LABEL, EVENT_MIC_LEVEL, level);
            }),
        });
    }
}
