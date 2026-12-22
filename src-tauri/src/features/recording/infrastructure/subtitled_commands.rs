// Les commandes de la version sous-titrée, que la fenêtre de fin appelle : « Créer une version
// sous-titrée », « Annuler », « Ouvrir ». Comme les autres commandes de la fenêtre, elles ne reçoivent
// aucun chemin de la page : le cœur retrouve la vidéo par le nom de la fenêtre (`finish-<n>`). Elles
// sont réexportées par `finish_commands.rs`, où la fenêtre de fin les prend.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use tauri::{Emitter, Manager, State};

use super::finish_captions_first::{CaptionsFirst, CaptionsReady};
use super::finish_commands::{not_a_finish_window, video_id};
use super::finish_window::{EVENT_SUBTITLED_PROGRESS, FinishWindows};
use crate::features::camera::bubble_tracking::BubbleTracking;
use crate::features::camera::domain::bubble_trace::BubbleTrace;
use crate::features::captions::infrastructure::captions_prompt_window::CaptionsPromptWindow;
use crate::features::captions::infrastructure::model_window::CaptionModelWindow;
use crate::features::captions::infrastructure::subtitled_video::{
    SubtitledControl, SubtitledError, create_subtitled_video_styled,
};
use crate::features::captions::jobs::CaptionStatus;
use crate::features::export::export_jobs::ExportJobs;
use crate::features::recording::finish::VideoFolder;
use crate::features::settings::SettingsService;

/// « Créer une version sous-titrée » : `<nom> (sous-titres).mp4` à côté de la vidéo, avec le `.srt` qui
/// est sur le disque. Sans `.srt`, le créateur est d'abord invité à générer les sous-titres (T44).
/// Rend `true` une fois le fichier créé, `false` si rien n'est créé parce que le créateur a refusé ou
/// que la transcription n'a rien donné (la fenêtre dit déjà pourquoi), ou un message pour le créateur
/// (annulée, fenêtre fermée, proposition déjà ouverte ailleurs, échec). L'avancement part vers la
/// fenêtre à chaque pourcent. Le travail est long : il tourne sur un fil à part, la fenêtre reste libre.
#[tauri::command]
pub async fn create_subtitled_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<bool, String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    let recorded = finish
        .desk
        .recorded_path(id)
        .ok_or_else(not_a_finish_window)?;
    let video = ready_video(&finish, id)?;
    if window.state::<ExportJobs>().is_running(id) {
        return Err("Attendez la fin de l'export, ou annulez-le.".into());
    }
    let cancel = begin_creation(&finish, id, &recorded)?;
    let (first, bubble) = captions_and_bubble(&window, &finish, id, recorded);
    let control = subtitled_control(&window, &finish, id, cancel);
    // Le style est lu au lancement : un changement de réglage pendant la création n'y touche pas.
    let style = window.state::<SettingsService>().caption_style();
    let windows = finish.inner().clone();
    let created =
        tauri::async_runtime::spawn_blocking(move || -> Result<Option<PathBuf>, String> {
            if first.ensure(&video, &control.cancel)? == CaptionsReady::No {
                return Ok(None);
            }
            // Renommée pendant la transcription : le `.srt` suit la vidéo.
            let video = windows.desk.current_path(id).unwrap_or(video);
            create_subtitled_video_styled(&video, control, &bubble, &style)
                .map(Some)
                .map_err(|error| error.message().to_string())
        })
        .await
        .unwrap_or_else(|_| Err(SubtitledError::CannotEncode.message().to_string()));
    let path = created.as_ref().ok().cloned().flatten();
    finish.subtitled.finish(id, path);
    created.map(|path| path.is_some())
}

/// Refuse si la transcription de la vidéo tourne ou si une création est déjà en cours ; sinon marque la
/// création comme commencée et rend son drapeau d'arrêt.
fn begin_creation(
    finish: &FinishWindows,
    id: u32,
    recorded: &Path,
) -> Result<Arc<AtomicBool>, String> {
    if let Some(CaptionStatus::Transcribing { .. }) = finish.captions.status(recorded) {
        return Err(
            "Les sous-titres sont en cours de transcription : attendez sa fin, ou annulez-la."
                .into(),
        );
    }
    finish
        .subtitled
        .begin(id)
        .ok_or_else(|| "La version sous-titrée est déjà créée ou en cours de création.".to_string())
}

/// Ce qu'il faut pour s'assurer des sous-titres de la vidéo `id` (proposition, modèle, son du PC), et
/// où était la bulle caméra pendant l'enregistrement (rien pour une vidéo d'une session passée).
fn captions_and_bubble(
    window: &tauri::Window,
    finish: &FinishWindows,
    id: u32,
    recorded: PathBuf,
) -> (CaptionsFirst, BubbleTrace) {
    let bubble = window.state::<BubbleTracking>().traces.of(&recorded);
    let first = CaptionsFirst {
        service: finish.caption_service.clone(),
        prompt: window.state::<CaptionsPromptWindow>().inner().clone(),
        model: window.state::<CaptionModelWindow>().inner().clone(),
        has_pc_sound: finish.pc_sound.has_pc_sound(id),
        recorded,
    };
    (first, bubble)
}

/// La vidéo de la fenêtre, à condition qu'elle soit prête et encore dans son dossier.
fn ready_video(finish: &FinishWindows, id: u32) -> Result<PathBuf, String> {
    finish
        .desk
        .current_path(id)
        .filter(|path| finish.desk.is_ready(id) && path.is_file())
        .ok_or_else(|| {
            "La vidéo est introuvable : Wouzz ne peut pas créer sa version sous-titrée.".into()
        })
}

/// L'arrêt demandé et l'avancement de la création, annoncé à cette fenêtre à chaque pourcent.
fn subtitled_control(
    window: &tauri::Window,
    finish: &FinishWindows,
    id: u32,
    cancel: Arc<AtomicBool>,
) -> SubtitledControl {
    let (versions, window) = (finish.subtitled.clone(), window.clone());
    let progress = Box::new(move |percent| {
        if versions.progress(id, percent) {
            let _ = window.emit_to(window.label(), EVENT_SUBTITLED_PROGRESS, percent);
        }
    });
    SubtitledControl { cancel, progress }
}

/// « Annuler » la création de la version sous-titrée : elle s'arrête, son fichier de travail est
/// effacé, la vidéo reste intacte ; une transcription lancée par la création s'arrête aussi. La page
/// ne désigne rien : le cœur retrouve la fenêtre.
#[tauri::command]
pub fn cancel_subtitled_video(window: tauri::Window, finish: State<'_, FinishWindows>) {
    let Some(id) = video_id(&window) else {
        return;
    };
    finish.subtitled.cancel(id);
    if let Some(recorded) = finish.desk.recorded_path(id) {
        finish.captions.cancel(&recorded);
    }
}

/// « Ouvrir » la version sous-titrée créée depuis cette fenêtre, dans le lecteur par défaut.
#[tauri::command]
pub async fn open_subtitled_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    let path = finish
        .subtitled
        .created_path(id)
        .filter(|path| path.is_file())
        .ok_or("La version sous-titrée est introuvable.")?;
    finish.folder.open(&path).map_err(|_| {
        "Windows n'a pas pu ouvrir la vidéo. Vérifiez qu'un lecteur vidéo est installé.".to_string()
    })
}
