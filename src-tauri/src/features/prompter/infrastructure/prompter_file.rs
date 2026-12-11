// Un fichier JSON du prompteur dans `%APPDATA%\Wouzz` : lecture bornée (absent ou trop gros : origine ;
// présent mais inaccessible : écritures refusées pour ne jamais écraser le vrai contenu) et écriture sûre
// (fichier temporaire, puis remplacement). Partagé par le texte, les préférences et la géométrie.
// Ne connaît pas le contenu : chaque magasin lit et vérifie le sien.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::features::settings::infrastructure::settings_store::write_replacing;

/// Ce que donne la lecture brute du fichier.
pub enum RawContent {
    Text(String),
    /// Absent ou trop gros : on repart de l'origine, le fichier reste tel quel.
    Origin,
    /// Présent mais inaccessible (verrou d'un antivirus…) : origine, écritures refusées.
    Unreadable,
}

pub struct PrompterFile {
    folder: PathBuf,
    file_name: &'static str,
    temp_name: &'static str,
    max_bytes: u64,
    /// Une écriture à la fois : deux enregistrements rapprochés ne se mélangent pas.
    writing: Mutex<()>,
    /// La dernière lecture a échoué sur un fichier présent : une écriture écraserait le vrai contenu.
    unread: AtomicBool,
}

/// Un fichier absent est normal (premier lancement) ; toute autre erreur de lecture veut dire que le
/// fichier est peut-être là, juste momentanément inaccessible.
pub fn is_unreadable(kind: io::ErrorKind) -> bool {
    kind != io::ErrorKind::NotFound
}

/// `%APPDATA%\Wouzz`, comme les réglages ; le dossier temporaire sert de repli sans `APPDATA`.
pub fn app_data_folder() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Wouzz")
}

impl PrompterFile {
    pub fn new(
        folder: PathBuf,
        file_name: &'static str,
        temp_name: &'static str,
        max_bytes: u64,
    ) -> Self {
        Self {
            folder,
            file_name,
            temp_name,
            max_bytes,
            writing: Mutex::new(()),
            unread: AtomicBool::new(false),
        }
    }

    pub fn read(&self) -> RawContent {
        let content = self.read_now();
        self.unread
            .store(matches!(content, RawContent::Unreadable), Ordering::SeqCst);
        content
    }

    fn read_now(&self) -> RawContent {
        let path = self.folder.join(self.file_name);
        let size = match fs::metadata(&path) {
            Ok(metadata) => metadata.len(),
            Err(error) if is_unreadable(error.kind()) => return RawContent::Unreadable,
            Err(_) => return RawContent::Origin,
        };
        if size > self.max_bytes {
            return RawContent::Origin;
        }
        match fs::read_to_string(path) {
            Ok(text) => RawContent::Text(text),
            Err(error) if is_unreadable(error.kind()) => RawContent::Unreadable,
            Err(_) => RawContent::Origin,
        }
    }

    /// Écrit `json` en remplaçant le fichier ; refusé tant que la dernière lecture a échoué.
    pub fn write(&self, json: &str) -> io::Result<()> {
        if self.unread.load(Ordering::SeqCst) {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        write_replacing(&self.folder, self.file_name, self.temp_name, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_file_is_a_normal_origin() {
        assert!(!is_unreadable(io::ErrorKind::NotFound));
        assert!(is_unreadable(io::ErrorKind::PermissionDenied));
        assert!(is_unreadable(io::ErrorKind::Other));
    }
}
