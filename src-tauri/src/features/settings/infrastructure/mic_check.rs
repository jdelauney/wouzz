// La vérification du micro de l'accueil (étape 2) : le nom du micro par défaut et sa jauge, envoyés
// à la fenêtre « onboarding » par l'événement `mic-check`. Le micro ne s'ouvre qu'en arrivant à
// l'étape 2 (`start_mic_check`) et se ferme dès qu'on la quitte (`stop_mic_check`, ou fermeture de
// l'accueil) : le voyant de confidentialité de Windows ne reste pas allumé. Rien n'est enregistré.

use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Emitter, State};

use super::onboarding_window::{ONBOARDING_LABEL, is_onboarding};
use crate::features::recording::infrastructure::mic_level::MicLevelMeter;
use crate::features::recording::infrastructure::mic_warning_window::open_privacy_settings;

/// Nom de l'événement reçu par l'accueil (voir `onboarding-api.ts`).
const MIC_CHECK_EVENT: &str = "mic-check";

/// La jauge en marche, s'il y en a une. Géré par Tauri : une seule à la fois.
#[derive(Default)]
pub struct MicCheck {
    meter: Mutex<Option<MicLevelMeter>>,
}

impl MicCheck {
    /// (Re)démarre la jauge : une vérification déjà en cours est fermée d'abord.
    fn restart(&self, app: AppHandle) {
        let meter = MicLevelMeter::start(move |event| {
            let _ = app.emit_to(ONBOARDING_LABEL, MIC_CHECK_EVENT, event);
        });
        let mut current = self.meter.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(previous) = current.take() {
            previous.stop();
        }
        match meter {
            Ok(meter) => *current = Some(meter),
            // Sans jauge, l'accueil bascule seul sur « aucun micro » après son délai d'attente.
            Err(reason) => eprintln!("accueil : {reason}"),
        }
    }

    /// Ferme le micro. Sans effet si rien n'est ouvert ; ne bloque jamais.
    pub fn stop(&self) {
        let mut current = self.meter.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(meter) = current.take() {
            meter.stop();
        }
    }
}

/// Arrivée à l'étape 2 (ou « Vérifier de nouveau ») : ouvre le micro et envoie son nom et ses niveaux.
#[tauri::command]
pub fn start_mic_check(window: tauri::Window, app: AppHandle, check: State<'_, MicCheck>) {
    if is_onboarding(&window) {
        check.restart(app);
    }
}

/// Départ de l'étape 2 (« Précédent », « Terminer », fermeture) : ferme le micro.
#[tauri::command]
pub fn stop_mic_check(window: tauri::Window, check: State<'_, MicCheck>) {
    if is_onboarding(&window) {
        check.stop();
    }
}

/// « Ouvrir les paramètres du micro » : la même page de Windows que l'avertissement d'enregistrement.
#[tauri::command]
pub fn open_mic_settings(window: tauri::Window) {
    if !is_onboarding(&window) {
        return;
    }
    if let Err(reason) = open_privacy_settings() {
        eprintln!("accueil : {reason}");
    }
}
