// L'adaptateur Windows de `VideoFolder` (fenêtres de fin) : ouvre une vidéo ou la montre dans l'Explorateur,
// par le plugin opener, et la déplace sans écraser un fichier existant.

use std::path::Path;

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use super::finish_window::log_failure;
use super::video_move::move_without_replacing;
use crate::features::recording::finish::{MoveRefused, OpenRefused, VideoFolder};

/// L'adaptateur Windows de `VideoFolder` : le lecteur et l'Explorateur de Windows, par le plugin opener.
pub struct SystemVideoFolder {
    pub(super) app: AppHandle,
}

impl VideoFolder for SystemVideoFolder {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn open(&self, path: &Path) -> Result<(), OpenRefused> {
        let target = path.to_string_lossy().into_owned();
        self.app
            .opener()
            .open_path(target, None::<&str>)
            .map_err(|error| refused(&format!("ouverture : {error}")))
    }

    fn reveal(&self, path: &Path) -> Result<(), OpenRefused> {
        self.app
            .opener()
            .reveal_item_in_dir(path)
            .map_err(|error| refused(&format!("affichage dans le dossier : {error}")))
    }

    fn move_without_replacing(&self, from: &Path, to: &Path) -> Result<(), MoveRefused> {
        move_without_replacing(from, to)
    }
}

fn refused(reason: &str) -> OpenRefused {
    log_failure(reason);
    OpenRefused
}
