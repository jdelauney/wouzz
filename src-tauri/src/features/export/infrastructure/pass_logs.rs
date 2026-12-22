// Les journaux des deux passes d'un export limité en poids : un dossier propre à chaque export, sous
// `%TEMP%\Wouzz\export-passes`, effacé à sa fin quelle qu'elle soit, et au lancement s'il en reste.
// `ffmpeg` travaille dans ce dossier : le nom du journal reste relatif, sans accent ni espace.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

use super::retried_removal::remove_retrying;

static NEXT_FOLDER: AtomicU32 = AtomicU32::new(0);

/// Où vont les dossiers de passes de l'application.
pub fn passes_root() -> PathBuf {
    std::env::temp_dir().join("Wouzz").join("export-passes")
}

/// Le dossier d'un export : effacé, journaux compris, quand il sort de portée.
pub(super) struct PassFolder(PathBuf);

impl PassFolder {
    pub fn create(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        loop {
            let number = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
            let folder = root.join(format!("{}-{number}", process::id()));
            match fs::create_dir(&folder) {
                Ok(()) => return Ok(Self(folder)),
                // Laissé par un ancien Wouzz du même numéro : on prend le suivant.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for PassFolder {
    fn drop(&mut self) {
        if remove_retrying(|| fs::remove_dir_all(&self.0)).is_err() {
            eprintln!("export : journaux de passe non effacés");
        }
    }
}

/// Le nom que `PassFolder::create` donne : `<numéro de Wouzz>-<numéro d'export>`.
fn is_pass_folder(name: &str) -> bool {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    name.split_once('-')
        .is_some_and(|(process, export)| is_number(process) && is_number(export))
}

/// Efface les dossiers de passes qu'un export interrompu (Wouzz quitté) a laissés sous `root`. `%TEMP%`
/// est ouvert à tous les programmes : une racine remplacée par un lien ou une jonction n'est pas suivie,
/// et seuls les dossiers nommés par Wouzz sont effacés.
pub fn clean_leftover_passes(root: &Path) {
    // Sans suivre le lien : un lien et une jonction ne sont pas « des dossiers » ici.
    if !fs::symlink_metadata(root).is_ok_and(|data| data.is_dir()) {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        let is_ours = entry.file_name().to_str().is_some_and(is_pass_folder);
        if is_folder && is_ours && fs::remove_dir_all(entry.path()).is_err() {
            eprintln!("export : journaux de passe non effacés");
        }
    }
}
