// Fichier `settings.json` : lecture sans confiance (tout fichier douteux redonne les réglages par
// défaut) et écriture sûre (fichier temporaire, puis remplacement).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use crate::features::settings::{LoadedSettings, Settings, SettingsStore};

const SETTINGS_FILE: &str = "settings.json";
const TEMP_FILE: &str = "settings.json.tmp";
/// Quelques dizaines d'octets suffisent : un fichier plus gros n'est pas le nôtre, on ne le lit pas.
const MAX_FILE_BYTES: u64 = 64 * 1024;
/// Une erreur d'E/S passagère (antivirus, fichier ouvert ailleurs) : on relit après une courte pause.
const READ_RETRIES: u32 = 3;
const READ_RETRY_PAUSE: Duration = Duration::from_millis(50);

pub struct FileSettingsStore {
    folder: PathBuf,
    /// Vrai quand le fichier n'a pas pu être lu au lancement pour une raison d'E/S : il n'est alors
    /// jamais réécrit, pour ne pas écraser des réglages qu'on n'a pas lus.
    unread: AtomicBool,
}

/// Vrai pour une erreur de lecture due au disque ou au système (verrou, fichier ouvert ailleurs), et
/// non à l'absence du fichier ni à son contenu.
fn is_io_failure(error: &io::Error) -> bool {
    !matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::InvalidData
    )
}

impl FileSettingsStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            unread: AtomicBool::new(false),
        }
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
            // Hors bornes : ce n'est pas un fichier de réglages lisible, pas une erreur d'E/S.
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "fichier de réglages trop gros",
            ));
        }
        fs::read_to_string(path)
    }

    /// Relit après une erreur d'E/S, jusqu'à `READ_RETRIES` fois. Un fichier absent ou au contenu
    /// illisible n'est jamais relu : la réponse ne changerait pas.
    fn read_with_retries(&self) -> io::Result<String> {
        let mut retries_left = READ_RETRIES;
        loop {
            match self.read_text() {
                Err(error) if retries_left > 0 && is_io_failure(&error) => {
                    retries_left -= 1;
                    thread::sleep(READ_RETRY_PAUSE);
                }
                result => return result,
            }
        }
    }
}

impl SettingsStore for FileSettingsStore {
    fn load_checked(&self) -> LoadedSettings {
        let text = match self.read_with_retries() {
            Ok(text) => text,
            // Premier lancement : pas de fichier, rien d'abîmé.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return LoadedSettings::intact(Settings::default());
            }
            // Contenu illisible ou hors bornes : le fichier est abîmé.
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                return LoadedSettings::damaged();
            }
            // Lecture impossible pour une raison d'E/S : le Tutoriel en mémoire, sans déclarer le
            // fichier abîmé, et sans jamais le réécrire tant qu'il n'a pas été lu. Le fichier existe,
            // donc l'accueil a déjà été fait : il ne réapparaît pas, et les effets démarrent.
            Err(_) => {
                self.unread.store(true, Ordering::Release);
                return LoadedSettings::intact(Settings {
                    onboarding_done: true,
                    ..Settings::default()
                });
            }
        };
        serde_json::from_str::<Settings>(&text)
            .ok()
            .and_then(Settings::into_valid)
            .map_or_else(LoadedSettings::damaged, LoadedSettings::intact)
    }

    fn save(&self, settings: &Settings) -> io::Result<()> {
        if self.unread.load(Ordering::Acquire) {
            return Err(io::Error::other(
                "fichier de réglages non lu : écriture gardée",
            ));
        }
        let text = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
        write_replacing(&self.folder, SETTINGS_FILE, TEMP_FILE, &text)
    }
}

/// Écriture sûre, commune aux fichiers de Wouzz : un arrêt brutal pendant l'écriture laisse l'ancien
/// fichier intact, car le texte va dans un fichier temporaire que l'on substitue d'un coup.
pub(crate) fn write_replacing(
    folder: &Path,
    file_name: &str,
    temp_name: &str,
    text: &str,
) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let temp = folder.join(temp_name);
    // `sync_all` : le contenu est sur le disque avant le remplacement, sinon une coupure de courant
    // pourrait laisser un fichier vide à la place de l'ancien.
    let mut file = fs::File::create(&temp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp, folder.join(file_name))
}
