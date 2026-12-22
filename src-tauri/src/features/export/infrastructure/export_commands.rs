// Les commandes d'export que la fenêtre de fin appelle : « Exporter… », « Annuler », « Ouvrir la vidéo
// exportée ». Elles ne reçoivent aucun chemin de la page : le cœur retrouve la vidéo par le nom de la
// fenêtre (`finish-<n>`), et toute autre fenêtre est refusée.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use tauri::{Emitter, Manager, State, WindowEvent};

use super::export_video::{ExportControl, ExportError, export_video};
use super::ffmpeg_locator::FfmpegLocator;
use crate::features::export::domain::export_profile::ExportProfile;
use crate::features::export::export_jobs::ExportJobs;
use crate::features::recording::infrastructure::finish_window::{FinishWindows, video_id_of};

/// L'avancement de l'export (0 à 99), annoncé à la fenêtre qui l'a lancé.
const EVENT_EXPORT_PROGRESS: &str = "export-progress";
const NOT_A_FINISH_WINDOW: &str = "Cette fenêtre ne permet pas d'exporter une vidéo.";

/// « Exporter… » : `<nom> (YouTube).mp4` à côté de la vidéo. Rend le nom du fichier créé, `None` si le
/// créateur a annulé, ou un message pour lui.
#[tauri::command]
pub async fn export_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    exports: State<'_, ExportJobs>,
) -> Result<Option<String>, String> {
    let (id, video) = finish
        .ready_video_of_window(window.label())
        .ok_or_else(|| ExportError::VideoNotFound.message().to_string())?;
    if finish.is_creating_subtitled(id) {
        return Err("Attendez la fin de la version sous-titrée, ou annulez-la.".into());
    }
    let cancel = exports.begin(id).ok_or("Un export est déjà en cours.")?;
    let control = export_control(window, cancel);
    let exported = tauri::async_runtime::spawn_blocking(move || run_export(video, control))
        .await
        .unwrap_or(Err(ExportError::Failed));
    exports.finish(id, exported.clone().ok());
    match exported {
        Ok(path) => Ok(path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())),
        Err(ExportError::Cancelled) => Ok(None),
        Err(error) => Err(error.message().to_string()),
    }
}

/// L'outil est cherché à chaque export, sur le fil de travail : son contrôle peut durer.
fn run_export(video: PathBuf, control: ExportControl) -> Result<PathBuf, ExportError> {
    let ffmpeg = FfmpegLocator::for_app().find().ok_or(ExportError::NoTool)?;
    export_video(&ffmpeg, &video, &ExportProfile::YOUTUBE, control)
}

fn export_control(window: tauri::Window, cancel: Arc<AtomicBool>) -> ExportControl {
    let progress = Box::new(move |percent: u8| {
        let _ = window.emit_to(window.label(), EVENT_EXPORT_PROGRESS, percent);
    });
    ExportControl { cancel, progress }
}

/// « Annuler » : l'export s'arrête, son fichier de travail est effacé, la vidéo reste intacte.
#[tauri::command]
pub fn cancel_export(window: tauri::Window, exports: State<'_, ExportJobs>) {
    if let Some(id) = video_id_of(window.label()) {
        exports.cancel(id);
    }
}

/// « Ouvrir la vidéo exportée », dans le lecteur par défaut.
#[tauri::command]
pub async fn open_exported_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    exports: State<'_, ExportJobs>,
) -> Result<(), String> {
    let id = video_id_of(window.label()).ok_or(NOT_A_FINISH_WINDOW)?;
    let path = exports
        .exported_path(id)
        .filter(|path| path.is_file())
        .ok_or("La vidéo exportée est introuvable.")?;
    finish.open_file(&path).map_err(|_| {
        "Windows n'a pas pu ouvrir la vidéo. Vérifiez qu'un lecteur vidéo est installé.".to_string()
    })
}

/// Une fenêtre de fin fermée annule son export : son numéro vient de son nom, la vidéo pouvant déjà
/// être oubliée.
pub fn on_window_event(app: &tauri::AppHandle, label: &str, event: &WindowEvent) {
    if !matches!(event, WindowEvent::Destroyed) {
        return;
    }
    if let (Some(id), Some(exports)) = (video_id_of(label), app.try_state::<ExportJobs>()) {
        exports.forget(id);
    }
}
