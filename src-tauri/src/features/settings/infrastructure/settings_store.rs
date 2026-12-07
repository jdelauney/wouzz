// Fichier `settings.json` : lecture sans confiance (tout fichier douteux redonne les réglages par
// défaut) et écriture sûre (fichier temporaire, puis remplacement).

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::features::settings::{LoadedSettings, Settings, SettingsStore};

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
    fn load_checked(&self) -> LoadedSettings {
        let text = match self.read_text() {
            Ok(text) => text,
            // Premier lancement : pas de fichier, rien d'abîmé.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return LoadedSettings::intact(Settings::default());
            }
            Err(_) => return LoadedSettings::damaged(),
        };
        serde_json::from_str::<Settings>(&text)
            .ok()
            .and_then(Settings::into_valid)
            .map_or_else(LoadedSettings::damaged, LoadedSettings::intact)
    }

    fn save(&self, settings: &Settings) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let text = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
        // Un arrêt brutal pendant l'écriture laisse l'ancien fichier intact : on remplace d'un coup.
        let temp = self.folder.join(TEMP_FILE);
        // `sync_all` : le contenu est sur le disque avant le remplacement, sinon une coupure de courant
        // pourrait laisser un fichier vide à la place de l'ancien.
        let mut file = fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, self.folder.join(SETTINGS_FILE))
    }
}
