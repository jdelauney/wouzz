// Fichier `prompter.json` : lecture sans confiance (un fichier absent, abîmé ou hors bornes redonne le
// document d'origine, sans toucher au fichier) et écriture sûre (fichier temporaire, puis remplacement).
// Le texte du créateur n'apparaît jamais dans un journal.

use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::features::prompter::domain::prompter_document::{DocumentError, PrompterDocument};
use crate::features::settings::infrastructure::settings_store::write_replacing;

const PROMPTER_FILE: &str = "prompter.json";
const TEMP_FILE: &str = "prompter.json.tmp";
/// 20 000 caractères valent au plus 80 Ko en UTF-8, un peu plus une fois échappés en JSON : un fichier
/// plus gros que cette borne n'est pas le nôtre, on ne le lit pas.
const MAX_FILE_BYTES: u64 = 512 * 1024;

/// Pourquoi un document n'est pas enregistré.
#[derive(Debug)]
pub enum SaveError {
    /// Hors bornes : refusé, l'ancien document est gardé tel quel.
    Invalid(DocumentError),
    /// Le fichier n'a pas pu être écrit (disque plein ou verrouillé).
    Write(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => error.fmt(formatter),
            Self::Write(_) => formatter
                .write_str("Le texte n'a pas pu être enregistré. Il reste affiché : réessayez."),
        }
    }
}

pub struct FilePrompterStore {
    folder: PathBuf,
    /// Une écriture à la fois : deux enregistrements rapprochés ne se mélangent pas.
    writing: Mutex<()>,
    /// Le fichier existe mais n'a pas pu être lu (verrou d'un antivirus…) : le prompteur est parti du
    /// document d'origine, une écriture écraserait le vrai texte. Elles sont refusées tant que la
    /// dernière lecture a échoué (même garde « non lu » que les réglages).
    unread: AtomicBool,
}

/// Un fichier absent est normal (premier lancement) ; toute autre erreur de lecture veut dire que le
/// fichier est peut-être là, juste momentanément inaccessible.
fn is_unreadable(kind: io::ErrorKind) -> bool {
    kind != io::ErrorKind::NotFound
}

/// Ce que donne la lecture du fichier : un document, ou « à l'origine » avec la raison.
enum Read {
    Document(PrompterDocument),
    /// Absent, trop gros, abîmé ou hors bornes : document d'origine, fichier laissé tel quel.
    Origin,
    /// Présent mais inaccessible : document d'origine, écritures refusées.
    Unreadable,
}

impl FilePrompterStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            writing: Mutex::new(()),
            unread: AtomicBool::new(false),
        }
    }

    /// `%APPDATA%\Wouzz`, comme les réglages ; le dossier temporaire sert de repli sans `APPDATA`.
    pub fn in_app_data() -> Self {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        Self::new(base.join("Wouzz"))
    }

    /// Le document gardé, ou celui d'origine si le fichier manque, est illisible ou hors bornes.
    pub fn load(&self) -> PrompterDocument {
        let (document, unread) = match self.read() {
            Read::Document(document) => (document, false),
            Read::Origin => (PrompterDocument::default(), false),
            Read::Unreadable => (PrompterDocument::default(), true),
        };
        self.unread.store(unread, Ordering::SeqCst);
        document
    }

    fn read(&self) -> Read {
        let path = self.folder.join(PROMPTER_FILE);
        let size = match fs::metadata(&path) {
            Ok(metadata) => metadata.len(),
            Err(error) if is_unreadable(error.kind()) => return Read::Unreadable,
            Err(_) => return Read::Origin,
        };
        if size > MAX_FILE_BYTES {
            return Read::Origin;
        }
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if is_unreadable(error.kind()) => return Read::Unreadable,
            Err(_) => return Read::Origin,
        };
        match serde_json::from_str::<PrompterDocument>(&text) {
            Ok(document) if document.validate().is_ok() => Read::Document(document),
            _ => Read::Origin,
        }
    }

    /// Écrit le document après l'avoir vérifié ; hors bornes, rien n'est écrit et l'ancien reste.
    pub fn save(&self, document: &PrompterDocument) -> Result<(), SaveError> {
        document.validate().map_err(SaveError::Invalid)?;
        let text = serde_json::to_string(document)
            .map_err(|error| SaveError::Write(io::Error::other(error)))?;
        if self.unread.load(Ordering::SeqCst) {
            return Err(SaveError::Write(io::Error::from(
                io::ErrorKind::PermissionDenied,
            )));
        }
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        write_replacing(&self.folder, PROMPTER_FILE, TEMP_FILE, &text).map_err(SaveError::Write)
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
