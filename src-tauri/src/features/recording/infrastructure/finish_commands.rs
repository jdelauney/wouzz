// Les commandes de la fenêtre de fin, que sa page appelle : ce qu'elle affiche, « Ouvrir »,
// « Renommer », « Afficher dans le dossier », « Fermer », et la hauteur de sa carte. La page ne donne
// jamais de chemin : le cœur connaît la vidéo, et reconnaît la fenêtre à son nom (`finish-<n>`).
// Les commandes de la version sous-titrée sont dans `subtitled_commands.rs` ; elles sont réexportées
// ici pour que `lib.rs` garde le même chemin.

use tauri::{LogicalSize, Manager, State};

use super::finish_window::{FINISH_WIDTH, FinishWindows, video_id_of};
pub use super::subtitled_commands::{
    cancel_subtitled_video, create_subtitled_video, open_subtitled_video,
};
use crate::features::captions::infrastructure::caption_origin_store::follow_video_rename;
use crate::features::captions::jobs::CaptionStatus;
use crate::features::export::infrastructure::export_commands::holds_closing;
use crate::features::recording::finish::VideoView;

/// Hauteur logique minimale de la fenêtre : en dessous, la carte serait illisible.
const MIN_HEIGHT: f64 = 120.0;
/// Espace gardé sous la fenêtre, sur l'écran (points logiques) : la carte ne dépasse jamais l'écran.
const SCREEN_MARGIN: f64 = 48.0;

/// Le numéro de la vidéo de la fenêtre. Il vient du nom que Tauri a donné à la fenêtre, jamais de
/// ce que la page envoie : une autre fenêtre ne peut pas agir sur une vidéo.
pub(super) fn video_id(window: &tauri::Window) -> Option<u32> {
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
        // La transcription de départ garde le même chemin que la vidéo : un échec ne défait pas le renommage.
        follow_video_rename(finish.origin.as_ref(), &before, &after);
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

/// « Fermer », la croix ou Échap : la fenêtre se ferme, la vidéo reste dans son dossier. Pendant un
/// export, elle reste ouverte et demande d'abord confirmation.
#[tauri::command]
pub fn close_finish(window: tauri::Window) {
    if video_id(&window).is_some() && !holds_closing(window.app_handle(), window.label()) {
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

pub(super) fn not_a_finish_window() -> String {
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
