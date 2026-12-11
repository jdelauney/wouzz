// Fichier `prompter.json` : lecture sans confiance (un fichier absent, abîmé ou hors bornes redonne le
// document d'origine, sans toucher au fichier ; un ancien fichier garde son texte) et écriture sûre.
// Le texte du créateur n'apparaît jamais dans un journal.

use std::fmt;
use std::io;
use std::path::PathBuf;

use super::prompter_file::{PrompterFile, RawContent, app_data_folder};
use crate::features::prompter::domain::prompter_document::{DocumentError, PrompterDocument};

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
    file: PrompterFile,
}

impl FilePrompterStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            file: PrompterFile::new(folder, PROMPTER_FILE, TEMP_FILE, MAX_FILE_BYTES),
        }
    }

    /// `%APPDATA%\Wouzz`, comme les réglages.
    pub fn in_app_data() -> Self {
        Self::new(app_data_folder())
    }

    /// Le document gardé, ou celui d'origine si le fichier manque, est illisible ou hors bornes.
    pub fn load(&self) -> PrompterDocument {
        match self.file.read() {
            RawContent::Text(text) => serde_json::from_str(&text)
                .ok()
                .and_then(PrompterDocument::from_untrusted)
                .unwrap_or_default(),
            RawContent::Origin | RawContent::Unreadable => PrompterDocument::default(),
        }
    }

    /// Écrit le document après l'avoir vérifié ; hors bornes, rien n'est écrit et l'ancien reste.
    pub fn save(&self, document: &PrompterDocument) -> Result<(), SaveError> {
        document.validate().map_err(SaveError::Invalid)?;
        // Une position hors bornes repart de zéro : elle ne coûte jamais le texte.
        let text = serde_json::to_string(&document.clone().with_valid_progress())
            .map_err(|error| SaveError::Write(io::Error::other(error)))?;
        self.file.write(&text).map_err(SaveError::Write)
    }
}
