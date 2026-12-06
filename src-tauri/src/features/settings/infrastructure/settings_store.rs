// Fichier `settings.json` : lecture sans confiance (tout fichier douteux redonne les réglages par
// défaut) et écriture sûre (fichier temporaire, puis remplacement).

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::features::settings::{Settings, SettingsStore};

const SETTINGS_FILE: &str = "settings.json";
const TEMP_FILE: &str = "settings.json.tmp";
/// Quelques dizaines d'octets suffisent : un fichier plus gros n'est pas le nôtre, on ne le lit pas.
const MAX_FILE_BYTES: u64 = 64 * 1024;

pub struct FileSettingsStore {
    folder: PathBuf,
}

impl FileSettingsStore {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// `%APPDATA%\Wouzz`. Sans `APPDATA` (cas rare), le dossier temporaire sert de repli : Wouzz
    /// démarre quand même.
    pub fn in_app_data() -> Self {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        Self::new(base.join("Wouzz"))
    }

    fn read_text(&self) -> io::Result<String> {
        let path = self.folder.join(SETTINGS_FILE);
        if fs::metadata(&path)?.len() > MAX_FILE_BYTES {
            return Err(io::Error::other("fichier de réglages trop gros"));
        }
        fs::read_to_string(path)
    }
}

impl SettingsStore for FileSettingsStore {
    fn load(&self) -> Settings {
        let Ok(text) = self.read_text() else {
            return Settings::default();
        };
        match serde_json::from_str::<Settings>(&text) {
            Ok(settings) => settings.or_default_if_invalid(),
            Err(_) => Settings::default(),
        }
    }

    fn save(&self, settings: &Settings) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let text = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
        // Un arrêt brutal pendant l'écriture laisse l'ancien fichier intact : on remplace d'un coup.
        let temp = self.folder.join(TEMP_FILE);
        fs::write(&temp, text)?;
        fs::rename(temp, self.folder.join(SETTINGS_FILE))
    }
}
