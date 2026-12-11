// Fichier `prompter.json` : lecture sans confiance (un fichier absent, abîmé ou hors bornes redonne le
// document d'origine, sans toucher au fichier) et écriture sûre (fichier temporaire, puis remplacement).
// Le texte du créateur n'apparaît jamais dans un journal.

use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;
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
}

impl FilePrompterStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            writing: Mutex::new(()),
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
        self.read().unwrap_or_default()
    }

    fn read(&self) -> Option<PrompterDocument> {
        let path = self.folder.join(PROMPTER_FILE);
        if fs::metadata(&path).ok()?.len() > MAX_FILE_BYTES {
            return None;
        }
        let text = fs::read_to_string(path).ok()?;
        let document: PrompterDocument = serde_json::from_str(&text).ok()?;
        document.validate().ok()?;
        Some(document)
    }

    /// Écrit le document après l'avoir vérifié ; hors bornes, rien n'est écrit et l'ancien reste.
    pub fn save(&self, document: &PrompterDocument) -> Result<(), SaveError> {
        document.validate().map_err(SaveError::Invalid)?;
        let text = serde_json::to_string(document)
            .map_err(|error| SaveError::Write(io::Error::other(error)))?;
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        write_replacing(&self.folder, PROMPTER_FILE, TEMP_FILE, &text).map_err(SaveError::Write)
    }
}
