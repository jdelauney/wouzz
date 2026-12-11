// Fichier `prompter-preferences.json` : les préférences du prompteur (apparence et lecture). Mêmes règles
// que `prompter.json` : écriture atomique, lecture bornée, fichier illisible non écrasé, fichier abîmé ou
// hors bornes : valeurs d'origine (le fichier reste tel quel).

use std::fmt;
use std::io;
use std::path::PathBuf;

use super::prompter_file::{PrompterFile, RawContent, app_data_folder};
use crate::features::prompter::domain::prompter_check::PreferencesError;
use crate::features::prompter::domain::prompter_preferences::PrompterPreferences;

const PREFERENCES_FILE: &str = "prompter-preferences.json";
const TEMP_FILE: &str = "prompter-preferences.json.tmp";
/// Les préférences tiennent en quelques Ko : un fichier plus gros n'est pas le nôtre.
const MAX_FILE_BYTES: u64 = 64 * 1024;

/// Pourquoi des préférences ne sont pas enregistrées.
#[derive(Debug)]
pub enum PreferencesSaveError {
    /// Hors bornes : refusées, les anciennes sont gardées telles quelles.
    Invalid(PreferencesError),
    /// Le fichier n'a pas pu être écrit (disque plein ou verrouillé).
    Write(io::Error),
}

impl fmt::Display for PreferencesSaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => error.fmt(formatter),
            Self::Write(_) => formatter.write_str(
                "Les préférences du prompteur n'ont pas pu être enregistrées. Réessayez.",
            ),
        }
    }
}

pub struct FilePrompterPreferencesStore {
    file: PrompterFile,
}

impl FilePrompterPreferencesStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            file: PrompterFile::new(folder, PREFERENCES_FILE, TEMP_FILE, MAX_FILE_BYTES),
        }
    }

    /// `%APPDATA%\Wouzz`, comme les réglages.
    pub fn in_app_data() -> Self {
        Self::new(app_data_folder())
    }

    /// Les préférences gardées, ou celles d'origine si le fichier manque, est illisible ou hors bornes.
    pub fn load(&self) -> PrompterPreferences {
        match self.file.read() {
            RawContent::Text(text) => serde_json::from_str(&text)
                .ok()
                .and_then(|value| PrompterPreferences::from_untrusted(value).ok())
                .unwrap_or_default(),
            RawContent::Origin | RawContent::Unreadable => PrompterPreferences::default(),
        }
    }

    /// Écrit les préférences après les avoir vérifiées ; hors bornes, rien n'est écrit.
    pub fn save(&self, preferences: &PrompterPreferences) -> Result<(), PreferencesSaveError> {
        preferences
            .validate()
            .map_err(PreferencesSaveError::Invalid)?;
        let text = serde_json::to_string(preferences)
            .map_err(|error| PreferencesSaveError::Write(io::Error::other(error)))?;
        self.file.write(&text).map_err(PreferencesSaveError::Write)
    }
}
