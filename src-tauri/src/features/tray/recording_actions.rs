// Ce que le menu, le raccourci, la barre, les surveillances et le panneau font de l'enregistrement :
// l'action se lance sur un fil à part, puis l'entrée du menu de secours et l'infobulle sont remises à
// jour, puis le panneau reçoit l'état (`PanelController::recording`).

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use tauri::{AppHandle, Manager, Runtime};

use super::menu_items::recording_label;
use super::panel_state::PanelController;
use super::{MenuControls, StartupStatus, TOOLTIP_RECORDING, TRAY_ID, tooltip};
use crate::features::input::domain::shortcut::{ShortcutAction, ShortcutMap};
use crate::features::input::infrastructure::hotkey::GlobalHotkeys;
use crate::features::prompter::infrastructure::prompter_window::PrompterWindow;
use crate::features::recording::{
    RecorderError, RecordingService, ScreenTarget, SessionError, ToggleOutcome,
};

/// Infobulle pendant une pause : la prise reste ouverte, « en cours » ne serait pas juste.
const TOOLTIP_PAUSED: &str = "Wouzz – enregistrement en pause";
const TOOLTIP_START_FAILED: &str =
    "Wouzz – l'enregistrement n'a pas pu démarrer. Vérifiez votre dossier Vidéos, puis réessayez.";
const TOOLTIP_FINISH_FAILED: &str =
    "Wouzz – la vidéo n'a pas pu être terminée proprement. Vérifiez le dossier Vidéos\\Wouzz.";

/// Ce qu'on demande à l'enregistrement. Le même appel vient du menu, du raccourci, de la barre ou du panneau.
#[derive(Clone, Copy, Debug)]
pub(super) enum RecordingOp {
    /// Démarrer ou arrêter (raccourci Ctrl + Maj + R).
    Toggle,
    /// Comme `Toggle`, mais le démarrage enregistre l'écran donné (menu de l'icône, panneau).
    ToggleOn(Option<ScreenTarget>),
    /// Mettre en pause, ou reprendre après le compte à rebours (case « Pause » du panneau).
    TogglePause,
    /// Mettre en pause (barre d'enregistrement).
    Pause,
    /// Reprendre après le compte à rebours (barre d'enregistrement).
    Resume,
    /// Arrêter sans jamais démarrer (barre d'enregistrement).
    Stop,
    /// Arrêter, en attendant un démarrage ou un arrêt en cours (surveillances : disque, capture).
    StopWhenFree,
}

/// Message de l'infobulle après un échec : en français, sans chemin ni erreur brute.
fn failure_tooltip(error: &SessionError) -> Option<&'static str> {
    match error {
        SessionError::Folder(_)
        | SessionError::Recorder(RecorderError::Start | RecorderError::NoScreen) => {
            Some(TOOLTIP_START_FAILED)
        }
        SessionError::Recorder(_) => Some(TOOLTIP_FINISH_FAILED),
        // Appui ignoré : l'état ne change pas, rien à dire. Disque plein : une notification l'a déjà dit.
        SessionError::NotReady | SessionError::NotRecording | SessionError::DiskFull => None,
    }
}

/// Fait l'opération sur le service, et rend ce qu'elle a donné.
pub(super) fn run_op(service: &RecordingService, op: RecordingOp) -> ToggleOutcome {
    match op {
        RecordingOp::Toggle => service.toggle(),
        RecordingOp::ToggleOn(screen) => service.toggle_on(screen),
        RecordingOp::TogglePause => service.toggle_pause(),
        RecordingOp::Pause => service.pause(),
        RecordingOp::Resume => service.resume_after_countdown(),
        RecordingOp::Stop => service.stop(),
        RecordingOp::StopWhenFree => service.stop_when_free(),
    }
}

impl PanelController {
    /// Le chemin commun de tout changement d'enregistrement : l'opération, puis l'entrée du menu et
    /// l'infobulle, puis le panneau. Rien n'est remis à jour si l'appui a été ignoré.
    pub(super) fn recording(&self, op: RecordingOp) -> ToggleOutcome {
        let outcome = self.deps.run_recording(op);
        // Appui ignoré ou annulé à l'avertissement du micro : rien n'a changé, rien à remettre à jour.
        if matches!(outcome, ToggleOutcome::Busy | ToggleOutcome::Cancelled) {
            return outcome;
        }
        if matches!(outcome, ToggleOutcome::Started) {
            self.watch_stops();
            // Un réglage qui change en pleine vidéo surprendrait le spectateur : les Réglages se ferment,
            // quel que soit le chemin du démarrage (raccourci, panneau, menu de secours).
            self.deps.close_settings();
        }
        self.deps.refresh_tray(&outcome);
        self.publish();
        outcome
    }

    /// Le même chemin, sur un fil à part : démarrer ou arrêter peut durer plusieurs secondes, et le
    /// menu et l'icône doivent rester réactifs. Un second appui pendant ce temps est ignoré.
    pub(super) fn recording_later(&self, op: RecordingOp) {
        let controller = self.clone();
        thread::spawn(move || {
            controller.recording(op);
        });
    }

    /// Un disque qui se remplit, ou une capture qui s'arrête seule, arrête par le même chemin que
    /// « Arrêter » : fenêtres fermées, menu et infobulle remis à « prêt », puis le panneau. Le message
    /// part ensuite, vidéo finalisée.
    fn watch_stops(&self) {
        let controller = self.clone();
        self.deps.watch_recording(Arc::new(move || {
            matches!(
                controller.recording(RecordingOp::StopWhenFree),
                ToggleOutcome::Stopped
            )
        }));
    }
}

/// L'infobulle de base, relue à chaque besoin : ce qui a démarré au lancement, et le raccourci de
/// l'enregistrement tel qu'il est maintenant (posé ou non). Une attribution réussie le met à jour.
#[derive(Clone)]
pub(super) struct BaseTooltip(Arc<Mutex<BaseState>>);

struct BaseState {
    startup: StartupStatus,
    record_label: String,
    record_posed: bool,
}

impl BaseTooltip {
    /// Au lancement, le raccourci de l'enregistrement est posé selon ce que le démarrage a constaté.
    pub(super) fn new(startup: StartupStatus, record_label: String) -> Self {
        let record_posed = startup.hotkey;
        let state = BaseState {
            startup,
            record_label,
            record_posed,
        };
        Self(Arc::new(Mutex::new(state)))
    }

    /// L'infobulle de base telle qu'elle est maintenant.
    pub(super) fn text(&self) -> String {
        let state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let status = StartupStatus {
            hotkey: state.record_posed,
            ..state.startup
        };
        tooltip(status, &state.record_label)
    }

    fn set_record(&self, record_label: &str, record_posed: bool) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.record_label = record_label.to_string();
        state.record_posed = record_posed;
    }
}

/// Après une attribution ou un « Rétablir » réussi : l'infobulle de base suit le raccourci de
/// l'enregistrement (posé ou non). Pendant un enregistrement, l'infobulle reste celle de l'enregistrement.
/// Appelée hors du fil principal (la commande des Réglages), comme le reste de la pose.
pub fn refresh_base_tooltip<R: Runtime>(
    app: &AppHandle<R>,
    table: &ShortcutMap,
    posed: &[ShortcutAction],
) {
    let Some(base) = app.try_state::<BaseTooltip>() else {
        return;
    };
    let record_label = table.get(ShortcutAction::Record).label();
    base.set_record(&record_label, posed.contains(&ShortcutAction::Record));
    let is_recording = app
        .try_state::<RecordingService>()
        .is_some_and(|service| service.is_recording());
    if is_recording {
        return;
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(base.text()));
    }
}

/// Remet à jour l'entrée du menu et l'infobulle selon l'état et ce qui vient de se passer.
pub(super) fn update_tray<R: Runtime>(controls: &MenuControls<R>, outcome: &ToggleOutcome) {
    let is_recording = controls.service.is_recording();
    if let Err(error) = controls
        .items
        .record
        .set_text(recording_label(is_recording))
    {
        eprintln!("Mise à jour du menu impossible : {error}");
    }
    let base = controls.base_tooltip.text();
    let tooltip: &str = match outcome {
        ToggleOutcome::Failed(error) => failure_tooltip(error).unwrap_or(base.as_str()),
        _ if is_recording && controls.service.is_paused() => TOOLTIP_PAUSED,
        _ if is_recording => TOOLTIP_RECORDING,
        _ => base.as_str(),
    };
    if let Some(tray) = controls.app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip));
    }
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
        // Le prompteur ouvert garde son texte et sa place avant que Wouzz ne s'arrête.
        if let Some(prompter) = app.try_state::<PrompterWindow>() {
            prompter.close_for_exit();
        }
        service.close_windows();
        if let Err(error) = service.finish() {
            // La vidéo déjà encodée reste dans le dossier ; seule la raison technique est journalisée.
            eprintln!("arrêt de l'enregistrement à la sortie : {error:?}");
        }
        app.exit(0);
    });
}
