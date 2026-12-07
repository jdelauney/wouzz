// Ce que le menu, le raccourci, la barre et les surveillances font de l'enregistrement : l'action
// se lance sur un fil à part, puis l'entrée du menu et l'infobulle sont remises à jour.

use std::sync::Arc;
use std::thread;

use tauri::{AppHandle, Manager, Runtime};

use super::menu_items::{pause_label, recording_label, system_sound_label};
use super::{MenuControls, TOOLTIP_RECORDING, TRAY_ID, panel_state};
use crate::features::input::infrastructure::hotkey::GlobalHotkeys;
use crate::features::recording::{RecorderError, RecordingService, SessionError, ToggleOutcome};

/// Infobulle pendant une pause : la prise reste ouverte, « en cours » ne serait pas juste.
const TOOLTIP_PAUSED: &str = "Wouzz – enregistrement en pause";
const TOOLTIP_START_FAILED: &str =
    "Wouzz – l'enregistrement n'a pas pu démarrer. Vérifiez votre dossier Vidéos, puis réessayez.";
const TOOLTIP_FINISH_FAILED: &str =
    "Wouzz – la vidéo n'a pas pu être terminée proprement. Vérifiez le dossier Vidéos\\Wouzz.";

/// Message de l'infobulle après un échec : en français, sans chemin ni erreur brute.
fn failure_tooltip(error: &SessionError) -> Option<&'static str> {
    match error {
        SessionError::Folder(_) | SessionError::Recorder(RecorderError::Start) => {
            Some(TOOLTIP_START_FAILED)
        }
        SessionError::Recorder(_) => Some(TOOLTIP_FINISH_FAILED),
        // Appui ignoré : l'état ne change pas, rien à dire. Disque plein : une notification l'a déjà dit.
        SessionError::NotReady | SessionError::NotRecording | SessionError::DiskFull => None,
    }
}

/// Démarrer (compte à rebours compris) ou arrêter peut durer plusieurs secondes : on le fait sur un
/// fil à part, pour que le menu et l'icône restent réactifs. Un second appui pendant ce temps est
/// ignoré.
///
/// L'action est ce qu'on fait du service (démarrer/arrêter, arrêter, arrêter en attendant).
pub(super) fn run_recording_action<R: Runtime>(
    app: &AppHandle<R>,
    action: impl FnOnce(&RecordingService) -> ToggleOutcome + Send + 'static,
) {
    let app = app.clone();
    thread::spawn(move || {
        perform_recording_action(&app, action);
    });
}

/// Fait l'action puis remet à jour l'entrée du menu et l'infobulle ; rend la main quand c'est
/// fini (la vidéo est alors finalisée). Sans effet (`Busy`) si l'icône n'est pas encore là.
fn perform_recording_action<R: Runtime>(
    app: &AppHandle<R>,
    action: impl FnOnce(&RecordingService) -> ToggleOutcome,
) -> ToggleOutcome {
    let Some(controls) = app.try_state::<MenuControls<R>>() else {
        return ToggleOutcome::Busy;
    };
    let outcome = action(&controls.service);
    // Appui ignoré ou annulé à l'avertissement du micro : rien n'a changé, rien à remettre à jour.
    if matches!(outcome, ToggleOutcome::Busy | ToggleOutcome::Cancelled) {
        return outcome;
    }
    if matches!(outcome, ToggleOutcome::Started) {
        watch_stops(app, &controls.service);
    }
    refresh_menu_and_tooltip(app, &controls, &outcome);
    outcome
}

fn refresh_menu_and_tooltip<R: Runtime>(
    app: &AppHandle<R>,
    controls: &MenuControls<R>,
    outcome: &ToggleOutcome,
) {
    let is_recording = controls.service.is_recording();
    if let Err(error) = controls
        .items
        .record
        .set_text(recording_label(is_recording))
    {
        eprintln!("Mise à jour du menu impossible : {error}");
    }
    // « Mettre en pause » / « Reprendre » suit l'état, quel que soit le chemin (menu, barre, raccourci,
    // surveillance) ; grisée, et remise à « Mettre en pause », dès que la prise est finie.
    let pause = &controls.items.pause;
    if pause
        .set_text(pause_label(controls.service.is_paused()))
        .is_err()
        || pause.set_enabled(is_recording).is_err()
    {
        eprintln!("Mise à jour du menu impossible");
    }
    // La vidéo est finie : le prochain enregistrement est celui de la case, le libellé redevient simple.
    if !is_recording {
        let _ = controls
            .items
            .system_sound
            .set_text(system_sound_label(false));
    }
    let tooltip = match outcome {
        ToggleOutcome::Failed(error) => failure_tooltip(error).unwrap_or(controls.base_tooltip),
        _ if is_recording && controls.service.is_paused() => TOOLTIP_PAUSED,
        _ if is_recording => TOOLTIP_RECORDING,
        _ => controls.base_tooltip,
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip));
    }
    // Raccourci, barre, menu ou panneau : tous passent ici, le panneau reçoit donc chaque changement.
    panel_state::publish(app);
}

/// Un disque qui se remplit, ou une capture qui s'arrête seule, arrête l'enregistrement par le même
/// chemin que « Arrêter » : fenêtres fermées, menu et infobulle remis à « prêt ». Le message part
/// ensuite, vidéo finalisée. L'arrêt attend un démarrage ou un arrêt en cours au lieu de l'ignorer.
fn watch_stops<R: Runtime>(app: &AppHandle<R>, service: &RecordingService) {
    let app = app.clone();
    service.watch(Arc::new(move || {
        let outcome = perform_recording_action(&app, RecordingService::stop_when_free);
        matches!(outcome, ToggleOutcome::Stopped)
    }));
}

/// « Quitter Wouzz » : le raccourci est coupé d'abord (aucune nouvelle prise pendant l'arrêt), puis
/// un enregistrement en cours est arrêté et sa vidéo finalisée (cela peut prendre quelques
/// secondes, d'où le fil à part), puis Wouzz quitte.
pub(super) fn quit_wouzz<R: Runtime>(app: &AppHandle<R>, service: &RecordingService) {
    let app = app.clone();
    let service = service.clone();
    thread::spawn(move || {
        if let Some(hotkey) = app.try_state::<GlobalHotkeys>() {
            hotkey.stop();
        }
        service.close_windows();
        if let Err(error) = service.finish() {
            // La vidéo déjà encodée reste dans le dossier ; seule la raison technique est journalisée.
            eprintln!("arrêt de l'enregistrement à la sortie : {error:?}");
        }
        app.exit(0);
    });
}
