// L'étape « outil d'export » de la fenêtre « export-choice » : quand aucun `ffmpeg` utilisable n'est
// trouvé, elle annonce le téléchargement, attend « Télécharger », montre l'avancement puis, en cas
// d'échec, son message. Rien ne part sur le réseau avant ce clic. « Annuler » passe par
// `answer_export_choice` (voir `export_window.rs`). La page ne choisit ni adresse ni chemin.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{Emitter, LogicalSize, Manager, State};
use tauri_plugin_opener::OpenerExt;

use super::export_window::{ChoiceDialog, EXPORT_CHOICE_LABEL, ExportChoiceWindow, Reply};
use super::ffmpeg_download::{FfmpegInstaller, InstallError, InstallStep, SOURCES_URL};

/// Envoyé à la fenêtre à chaque changement d'étape (`ToolState`).
const EVENT_TOOL_STATE: &str = "export-tool-state";
/// La carte de l'outil est plus basse que la liste des profils : la fenêtre, transparente mais qui
/// retient les clics, se resserre autour d'elle pendant que le créateur continue à travailler.
const TOOL_WIDTH: f64 = 560.0;
const TOOL_HEIGHT: f64 = 440.0;
const ACTION_REFUSED: &str = "Cette fenêtre ne permet pas cette action.";
const SOURCES_NOT_OPENED: &str = "Windows n'a pas pu ouvrir la page des sources.";

/// L'étape telle que la page la reçoit : une liste fermée de mots, jamais un message brut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolState {
    phase: &'static str,
    percent: u8,
    problem: Option<&'static str>,
    size_megabytes: u64,
}

impl ToolState {
    fn new(phase: &'static str, size_megabytes: u64) -> Self {
        Self {
            phase,
            percent: 0,
            problem: None,
            size_megabytes,
        }
    }

    fn of(step: InstallStep, size_megabytes: u64) -> Self {
        match step {
            InstallStep::Downloading(percent) => Self {
                percent,
                ..Self::new("downloading", size_megabytes)
            },
            InstallStep::Installing => Self::new("installing", size_megabytes),
        }
    }

    fn failed(error: InstallError, size_megabytes: u64) -> Self {
        Self {
            problem: Some(error.code()),
            ..Self::new("failed", size_megabytes)
        }
    }

    fn is_announce(self) -> bool {
        self.phase == "announce"
    }
}

impl ChoiceDialog {
    /// Annonce l'outil, attend l'accord, le télécharge. `None` : le créateur a renoncé, ou a refermé le
    /// message d'un échec. Bloque : hors du fil principal.
    pub fn install_tool(&self, installer: &FfmpegInstaller) -> Option<PathBuf> {
        let size = installer.size_megabytes();
        self.windows.show_tool(ToolState::new("announce", size));
        self.windows.fit_to_tool();
        if !matches!(self.wait_reply(), Some(Reply::Download)) {
            return None;
        }
        let mut show = |step| self.windows.show_tool(ToolState::of(step, size));
        match installer.install(&self.cancel, &mut show) {
            Ok(program) => Some(program),
            Err(InstallError::CANCELLED) => None,
            Err(error) => {
                eprintln!("outil d'export : échec « {} »", error.code());
                self.windows.show_tool(ToolState::failed(error, size));
                self.wait_reply();
                None
            }
        }
    }
}

impl ExportChoiceWindow {
    fn show_tool(&self, state: ToolState) {
        match self.session().as_mut() {
            Some(session) => session.tool = Some(state),
            None => return,
        }
        self.announce_tool(state);
    }

    fn announce_tool(&self, state: ToolState) {
        let _ = self
            .controls
            .app
            .emit_to(EXPORT_CHOICE_LABEL, EVENT_TOOL_STATE, state);
    }

    fn fit_to_tool(&self) {
        if let Some(window) = self.controls.app.get_webview_window(EXPORT_CHOICE_LABEL) {
            let _ = window.set_size(LogicalSize::new(TOOL_WIDTH, TOOL_HEIGHT));
            let _ = window.center();
        }
    }

    /// « Télécharger » : accepté une seule fois, et seulement depuis l'annonce.
    fn accept_download(&self) {
        let (reply, state) = {
            let mut guard = self.session();
            let Some(session) = guard.as_mut() else {
                return;
            };
            let Some(announced) = session.tool.filter(|state| state.is_announce()) else {
                return;
            };
            let state = ToolState::of(InstallStep::Downloading(0), announced.size_megabytes);
            session.tool = Some(state);
            (session.reply.clone(), state)
        };
        // Annoncé AVANT de lancer : un échec immédiat (hors ligne) ne doit pas être recouvert.
        self.announce_tool(state);
        let _ = reply.send(Reply::Download);
    }
}

/// « Télécharger » l'outil d'export.
#[tauri::command]
pub fn start_export_tool_download(
    window: tauri::Window,
    choices: State<'_, ExportChoiceWindow>,
) -> Result<(), String> {
    if window.label() != EXPORT_CHOICE_LABEL {
        return Err(ACTION_REFUSED.into());
    }
    choices.accept_download();
    Ok(())
}

/// « Voir le code source » : une adresse fixe du code, ouverte dans le navigateur par défaut.
#[tauri::command]
pub async fn open_export_tool_sources(window: tauri::Window) -> Result<(), String> {
    if window.label() != EXPORT_CHOICE_LABEL {
        return Err(ACTION_REFUSED.into());
    }
    window
        .app_handle()
        .opener()
        .open_url(SOURCES_URL, None::<&str>)
        .map_err(|_| SOURCES_NOT_OPENED.to_string())
}
