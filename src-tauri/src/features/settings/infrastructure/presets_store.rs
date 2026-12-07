// Fichier `presets.json` : les préréglages du créateur, à part de `settings.json` (un fichier de réglages
// abîmé ne fait pas perdre les préréglages, et inversement). Lecture sans confiance : chaque entrée est
// contrôlée seule, une entrée abîmée est écartée et les autres restent. Écriture sûre, comme `settings.json`.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::settings_store::write_replacing;
use crate::features::settings::domain::preset_book::{
    LoadedPresets, NamedPreset, PresetBook, PresetSaveError, PresetsStore,
};

const PRESETS_FILE: &str = "presets.json";
const TEMP_FILE: &str = "presets.json.tmp";
/// Le fichier illisible est mis de côté sous ce nom, pour qu'une écriture suivante ne l'efface pas.
const SET_ASIDE_FILE: &str = "presets.json.abime";
/// 19 préréglages d'au plus quelques centaines d'octets : un fichier plus gros n'est pas le nôtre.
const MAX_FILE_BYTES: u64 = 256 * 1024;
const FILE_VERSION: u32 = 1;

/// Le fichier tel qu'il s'écrit.
#[derive(Serialize)]
struct FileOut<'a> {
    version: u32,
    presets: &'a [NamedPreset],
}

/// Le fichier tel qu'il se lit : les entrées restent des valeurs brutes, contrôlées une à une.
#[derive(Deserialize)]
struct FileIn {
    version: u32,
    presets: Vec<Value>,
}

pub struct FilePresetsStore {
    folder: PathBuf,
    /// Vrai quand le fichier n'a pas pu être lu pour une raison d'E/S : il n'est alors jamais réécrit,
    /// pour ne pas écraser des préréglages qu'on n'a pas lus.
    unread: AtomicBool,
}

impl FilePresetsStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            unread: AtomicBool::new(false),
        }
    }

    /// `%APPDATA%\Wouzz`, à côté de `settings.json`.
    pub fn in_app_data() -> Self {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        Self::new(base.join("Wouzz"))
    }

    fn read_text(&self) -> io::Result<String> {
        let path = self.folder.join(PRESETS_FILE);
        if fs::metadata(&path)?.len() > MAX_FILE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "fichier de préréglages trop gros",
            ));
        }
        fs::read_to_string(path)
    }

    /// Le fichier entier est inutilisable : il est mis de côté (au mieux), la liste repart vide.
    fn set_aside(&self) -> LoadedPresets {
        let _ = fs::rename(
            self.folder.join(PRESETS_FILE),
            self.folder.join(SET_ASIDE_FILE),
        );
        LoadedPresets {
            book: PresetBook::default(),
            has_discarded: true,
        }
    }
}

/// Les entrées contrôlées une à une : nom valide, contenu dans ses bornes, nom jamais pris, limite
/// respectée. Tout ce qui ne passe pas est écarté, le reste est gardé dans l'ordre du fichier.
fn read_entries(entries: Vec<Value>) -> LoadedPresets {
    let mut book = PresetBook::default();
    let mut has_discarded = false;
    for entry in entries {
        let kept = serde_json::from_value::<NamedPreset>(entry)
            .ok()
            .is_some_and(|preset| book.create(&preset.name, preset.content).is_ok());
        has_discarded |= !kept;
    }
    LoadedPresets {
        book,
        has_discarded,
    }
}

impl PresetsStore for FilePresetsStore {
    fn load(&self) -> LoadedPresets {
        let text = match self.read_text() {
            Ok(text) => text,
            // Pas de fichier : aucun préréglage du créateur, rien d'abîmé.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return LoadedPresets::default();
            }
            Err(error) if error.kind() == io::ErrorKind::InvalidData => return self.set_aside(),
            Err(_) => {
                self.unread.store(true, Ordering::Release);
                return LoadedPresets::default();
            }
        };
        match serde_json::from_str::<FileIn>(&text) {
            Ok(file) if file.version == FILE_VERSION => read_entries(file.presets),
            _ => self.set_aside(),
        }
    }

    fn save(&self, book: &PresetBook) -> io::Result<()> {
        self.save_checked(book).map_err(|error| match error {
            PresetSaveError::Disk(error) => error,
            PresetSaveError::NotRead => {
                io::Error::other("fichier de préréglages non lu : écriture gardée")
            }
        })
    }

    fn save_checked(&self, book: &PresetBook) -> Result<(), PresetSaveError> {
        if self.unread.load(Ordering::Acquire) {
            return Err(PresetSaveError::NotRead);
        }
        let file = FileOut {
            version: FILE_VERSION,
            presets: book.customs(),
        };
        let text = serde_json::to_string_pretty(&file)
            .map_err(io::Error::other)
            .map_err(PresetSaveError::Disk)?;
        write_replacing(&self.folder, PRESETS_FILE, TEMP_FILE, &text).map_err(PresetSaveError::Disk)
    }
}
