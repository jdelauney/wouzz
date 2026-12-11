// Fichier `prompter-window.json` : la position et la taille de la fenêtre du prompteur, gardées d'une
// ouverture à l'autre. Un fichier absent ou abîmé donne « rien de gardé » : la fenêtre s'ouvre au centre.

use std::path::PathBuf;

use super::prompter_file::{PrompterFile, RawContent, app_data_folder};
use crate::features::prompter::domain::prompter_geometry::WindowGeometry;

const GEOMETRY_FILE: &str = "prompter-window.json";
const TEMP_FILE: &str = "prompter-window.json.tmp";
const MAX_FILE_BYTES: u64 = 4 * 1024;

pub struct FilePrompterGeometryStore {
    file: PrompterFile,
}

impl FilePrompterGeometryStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            file: PrompterFile::new(folder, GEOMETRY_FILE, TEMP_FILE, MAX_FILE_BYTES),
        }
    }

    pub fn in_app_data() -> Self {
        Self::new(app_data_folder())
    }

    pub fn load(&self) -> Option<WindowGeometry> {
        match self.file.read() {
            RawContent::Text(text) => serde_json::from_str(&text).ok(),
            RawContent::Origin | RawContent::Unreadable => None,
        }
    }

    /// Garde la géométrie ; un échec n'est pas grave (la fenêtre se rouvrira au centre).
    pub fn save(&self, geometry: &WindowGeometry) -> std::io::Result<()> {
        let text = serde_json::to_string(geometry).map_err(std::io::Error::other)?;
        self.file.write(&text)
    }
}
