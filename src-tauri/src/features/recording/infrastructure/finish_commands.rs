// Les commandes de la fenêtre de fin, que sa page appelle : ce qu'elle affiche, « Ouvrir »,
// « Renommer », « Afficher dans le dossier », « Fermer », et la hauteur de sa carte. La page ne donne
// jamais de chemin : le cœur connaît la vidéo, et reconnaît la fenêtre à son nom (`finish-<n>`).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use tauri::{Emitter, LogicalSize, State};

use super::finish_captions_first::{CaptionsFirst, CaptionsReady};
use super::finish_window::{EVENT_SUBTITLED_PROGRESS, FINISH_WIDTH, FinishWindows, video_id_of};
use crate::features::camera::bubble_tracking::BubbleTracking;
use crate::features::captions::infrastructure::captions_prompt_window::CaptionsPromptWindow;
use crate::features::captions::infrastructure::model_window::CaptionModelWindow;
use crate::features::captions::infrastructure::subtitled_video::{
    SubtitledControl, SubtitledError, create_subtitled_video_avoiding,
};
use crate::features::captions::jobs::CaptionStatus;
use crate::features::recording::finish::{VideoFolder, VideoView};

/// Hauteur logique minimale de la fenêtre : en dessous, la carte serait illisible.
const MIN_HEIGHT: f64 = 120.0;
/// Espace gardé sous la fenêtre, sur l'écran (points logiques) : la carte ne dépasse jamais l'écran.
const SCREEN_MARGIN: f64 = 48.0;

/// Le numéro de la vidéo de la fenêtre. Il vient du nom que Tauri a donné à la fenêtre, jamais de
/// ce que la page envoie : une autre fenêtre ne peut pas agir sur une vidéo.
fn video_id(window: &tauri::Window) -> Option<u32> {
    video_id_of(window.label())
}

/// Ce que la fenêtre affiche : nom, durée, état. `None` hors d'une fenêtre de fin.
#[tauri::command]
pub fn finish_video(window: tauri::Window, finish: State<'_, FinishWindows>) -> Option<VideoView> {
    let id = video_id(&window)?;
    finish.desk.view(id, finish.folder.as_ref())
}

/// L'état des sous-titres de la vidéo de la fenêtre ; `None` s'ils ne sont pas demandés.
#[tauri::command]
pub fn finish_captions(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Option<CaptionStatus> {
    let recorded = finish.desk.recorded_path(video_id(&window)?)?;
    finish.captions.status(&recorded)
}

/// « Annuler » la transcription : elle s'arrête, aucun `.srt`, la vidéo reste intacte. La page ne
/// désigne rien : le cœur retrouve la vidéo par le nom de la fenêtre.
#[tauri::command]
pub fn cancel_captions(window: tauri::Window, finish: State<'_, FinishWindows>) {
    let recorded = video_id(&window).and_then(|id| finish.desk.recorded_path(id));
    if let Some(recorded) = recorded {
        finish.captions.cancel(&recorded);
    }
}

/// « Ouvrir » : la vidéo se lit dans le lecteur par défaut. L'erreur est un message pour le créateur.
#[tauri::command]
pub async fn open_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .open(id, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Créer une version sous-titrée » : `<nom> (sous-titres).mp4` à côté de la vidéo, avec le `.srt` qui
/// est sur le disque. Sans `.srt`, le créateur est d'abord invité à générer les sous-titres (T44).
/// Rend `true` une fois le fichier créé, `false` si rien n'est créé parce que le créateur a refusé ou
/// que la transcription n'a rien donné (la fenêtre dit déjà pourquoi), ou un message pour le créateur
/// (annulée, fenêtre fermée, échec). L'avancement part vers la fenêtre à chaque pourcent. Le travail
/// est long : il tourne sur un fil à part, la fenêtre reste libre.
#[tauri::command]
pub async fn create_subtitled_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    tracking: State<'_, BubbleTracking>,
    prompt: State<'_, CaptionsPromptWindow>,
    model: State<'_, CaptionModelWindow>,
) -> Result<bool, String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    let recorded = finish
        .desk
        .recorded_path(id)
        .ok_or_else(not_a_finish_window)?;
    let video = ready_video(&finish, id)?;
    if let Some(CaptionStatus::Transcribing { .. }) = finish.captions.status(&recorded) {
        return Err(
            "Les sous-titres sont en cours de transcription : attendez sa fin, ou annulez-la."
                .into(),
        );
    }
    let cancel = finish
        .subtitled
        .begin(id)
        .ok_or("La version sous-titrée est déjà créée ou en cours de création.")?;
    let first = CaptionsFirst {
        service: finish.caption_service.clone(),
        prompt: prompt.inner().clone(),
        model: model.inner().clone(),
        has_pc_sound: finish.pc_sound.has_pc_sound(id),
        recorded,
    };
    // Où était la bulle caméra pendant l'enregistrement (rien pour une vidéo d'une session passée).
    let bubble = tracking.traces.of(&first.recorded);
    let control = subtitled_control(&window, &finish, id, cancel);
    let windows = finish.inner().clone();
    let created = tauri::async_runtime::spawn_blocking(move || {
        if first.ensure(&video, &control.cancel) == CaptionsReady::No {
            return Ok(None);
        }
        // Renommée pendant la transcription : le `.srt` suit la vidéo.
        let video = windows.desk.current_path(id).unwrap_or(video);
        create_subtitled_video_avoiding(&video, control, &bubble).map(Some)
    })
    .await
    .unwrap_or(Err(SubtitledError::CannotEncode));
    let path = created.as_ref().ok().cloned().flatten();
    finish.subtitled.finish(id, path);
    created
        .map(|path| path.is_some())
        .map_err(|error| error.message().to_string())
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

/// « Renommer » : le nom tapé par le créateur (sans extension). Le cœur le revérifie et construit
/// lui-même le fichier visé ; la page ne donne jamais de chemin. Rend la vidéo à jour, ou la raison
/// du refus en français : la vidéo garde alors son ancien nom.
#[tauri::command]
pub async fn rename_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    name: String,
) -> Result<VideoView, String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    let before = finish.desk.current_path(id);
    let view = finish
        .desk
        .rename(id, &name, finish.folder.as_ref())
        .map_err(|error| error.message())?;
    // Le `.srt` (déjà écrit, ou à écrire par la transcription en cours) prend le nouveau nom.
    let after = finish.desk.current_path(id);
    let recorded = finish.desk.recorded_path(id);
    if let (Some(recorded), Some(before), Some(after)) = (recorded, before, after) {
        finish.captions.video_renamed(&recorded, &before, &after);
    }
    Ok(view)
}

/// « Afficher dans le dossier » : l'Explorateur s'ouvre sur la vidéo, sélectionnée.
#[tauri::command]
pub async fn reveal_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .reveal(id, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Ouvrir le dossier Vidéos\Wouzz » : ce qui reste quand la vidéo a disparu.
#[tauri::command]
pub async fn open_videos_folder(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .open_folder(id, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Fermer », la croix ou Échap : la fenêtre se ferme, la vidéo reste dans son dossier.
#[tauri::command]
pub fn close_finish(window: tauri::Window) {
    if video_id(&window).is_some() {
        let _ = window.destroy();
    }
}

/// La fenêtre épouse sa carte : la page mesure la carte et donne sa hauteur (points logiques). La
/// largeur ne change pas ; la hauteur est bornée à l'écran, quoi que la page envoie.
#[tauri::command]
pub fn fit_finish_window(window: tauri::Window, height: f64) -> Result<(), String> {
    if video_id(&window).is_none() {
        return Err(not_a_finish_window());
    }
    let screen_height = window
        .current_monitor()
        .ok()
        .flatten()
        .map_or(f64::MAX, |monitor| {
            f64::from(monitor.size().height) / monitor.scale_factor()
        });
    window
        .set_size(LogicalSize::new(
            FINISH_WIDTH,
            fitted_height(height, screen_height),
        ))
        .map_err(|error| format!("taille de la fenêtre de fin : {error}"))
}

/// La hauteur demandée, ramenée entre `MIN_HEIGHT` et la hauteur de l'écran moins sa marge ; une
/// valeur qui n'est pas un nombre fini donne la hauteur minimale.
pub(super) fn fitted_height(requested: f64, screen_height: f64) -> f64 {
    let requested = if requested.is_finite() {
        requested
    } else {
        MIN_HEIGHT
    };
    let max_height = (screen_height - SCREEN_MARGIN).max(MIN_HEIGHT);
    requested.clamp(MIN_HEIGHT, max_height)
}

fn not_a_finish_window() -> String {
    "Cette fenêtre ne correspond pas à une vidéo. Fermez cette fenêtre.".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_height_that_fits_on_the_screen() {
        assert_eq!(fitted_height(330.0, 1080.0), 330.0);
    }

    #[test]
    fn never_exceeds_the_screen_nor_goes_under_the_minimum() {
        assert_eq!(fitted_height(5000.0, 720.0), 720.0 - SCREEN_MARGIN);
        assert_eq!(fitted_height(-10.0, 720.0), MIN_HEIGHT);
        assert_eq!(fitted_height(f64::NAN, 720.0), MIN_HEIGHT);
        assert_eq!(fitted_height(f64::INFINITY, 720.0), MIN_HEIGHT);
    }
}
