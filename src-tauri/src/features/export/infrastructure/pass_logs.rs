// Les journaux des deux passes d'un export limité en poids : un dossier propre à chaque export, sous
// `%TEMP%\Wouzz\export-passes`, effacé à sa fin quelle qu'elle soit, et au lancement s'il en reste.
// `ffmpeg` travaille dans ce dossier : le nom du journal reste relatif, sans accent ni espace.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::Duration;

/// Un `ffmpeg` qu'on vient d'arrêter relâche ses fichiers avec un léger retard.
const REMOVE_ATTEMPTS: u32 = 50;
const REMOVE_WAIT: Duration = Duration::from_millis(100);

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
        for _ in 0..REMOVE_ATTEMPTS {
            match fs::remove_dir_all(&self.0) {
                Ok(()) => return,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return,
                Err(_) => thread::sleep(REMOVE_WAIT),
            }
        }
        eprintln!("export : journaux de passe non effacés");
    }
}

/// Efface les dossiers de passes qu'un export interrompu (Wouzz quitté) a laissés sous `root`.
pub fn clean_leftover_passes(root: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if is_folder && fs::remove_dir_all(entry.path()).is_err() {
            eprintln!("export : journaux de passe non effacés");
        }
    }
}
