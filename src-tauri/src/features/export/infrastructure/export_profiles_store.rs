// Fichier `export-profiles.json` : les profils d'export du créateur, à part des réglages et des
// préréglages. Lecture sans confiance : un fichier abîmé est mis de côté, une entrée invalide est
// écartée seule. Écriture sûre, comme `settings.json`. Le fichier est relu à chaque fois.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::features::export::domain::export_profile_book::{
    ExportProfileBook, PersonalProfile, ProfileError,
};
use crate::features::export::domain::profile_settings::ProfileSettings;
use crate::features::settings::infrastructure::settings_store::write_replacing;

const PROFILES_FILE: &str = "export-profiles.json";
const TEMP_FILE: &str = "export-profiles.json.tmp";
/// Le fichier abîmé est gardé sous ce nom, pour qu'une écriture suivante ne l'efface pas.
const SET_ASIDE_FILE: &str = "export-profiles.json.abime";
/// 20 profils d'au plus quelques centaines d'octets : un fichier plus gros n'est pas le nôtre.
const MAX_FILE_BYTES: u64 = 64 * 1024;
const FILE_VERSION: u32 = 1;
const NOT_SAVED: &str = "Le profil n'a pas pu être enregistré. Vos réglages sont toujours là : réessayez, ou exportez sans enregistrer.";

#[derive(Serialize)]
struct FileOut<'a> {
    version: u32,
    profiles: &'a [PersonalProfile],
}

/// Les entrées restent des valeurs brutes, contrôlées une à une.
#[derive(Deserialize)]
struct FileIn {
    version: u32,
    profiles: Vec<Value>,
}

/// Pourquoi un profil n'a pas été enregistré.
#[derive(Debug)]
pub enum ProfileSaveError {
    Refused(ProfileError),
    Disk(io::Error),
}

impl ProfileSaveError {
    /// Le message du créateur : sans chemin ni détail du système.
    pub fn message(&self) -> &'static str {
        match self {
            Self::Refused(reason) => reason.message(),
            Self::Disk(_) => NOT_SAVED,
        }
    }
}

pub struct ExportProfilesStore {
    folder: PathBuf,
    /// Deux enregistrements lancés ensemble (double clic) passent l'un après l'autre.
    writing: Mutex<()>,
}

impl ExportProfilesStore {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            writing: Mutex::new(()),
        }
    }

    /// `%APPDATA%\Wouzz`, à côté de `settings.json`.
    pub fn in_app_data() -> Self {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        Self::new(base.join("Wouzz"))
    }

    /// `Err` seulement si le fichier existe et n'a pas pu être lu : il ne doit alors pas être réécrit.
    pub fn load(&self) -> io::Result<ExportProfileBook> {
        let path = self.folder.join(PROFILES_FILE);
        let text = match fs::metadata(&path) {
            Ok(data) if data.len() > MAX_FILE_BYTES => return Ok(self.set_aside()),
            Ok(_) => fs::read_to_string(&path),
            Err(error) => Err(error),
        };
        match text {
            Ok(text) => Ok(self.read(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Default::default()),
            // Pas du texte : le contenu est abîmé.
            Err(error) if error.kind() == io::ErrorKind::InvalidData => Ok(self.set_aside()),
            Err(error) => Err(error),
        }
    }

    /// Ajoute un profil au fichier. Rend la liste à jour et l'identifiant du nouveau profil.
    pub fn add(
        &self,
        profile: PersonalProfile,
    ) -> Result<(ExportProfileBook, String), ProfileSaveError> {
        self.change(|book| book.add(profile))
    }

    pub fn update(
        &self,
        id: &str,
        settings: ProfileSettings,
    ) -> Result<ExportProfileBook, ProfileSaveError> {
        let (book, ()) = self.change(|book| book.update(id, settings))?;
        Ok(book)
    }

    /// Rend la liste à jour et le nouvel identifiant.
    pub fn rename(
        &self,
        id: &str,
        name: &str,
    ) -> Result<(ExportProfileBook, String), ProfileSaveError> {
        self.change(|book| book.rename(id, name))
    }

    pub fn delete(&self, id: &str) -> Result<ExportProfileBook, ProfileSaveError> {
        let (book, ()) = self.change(|book| book.delete(id))?;
        Ok(book)
    }

    /// Relit, modifie puis réécrit, un appel à la fois. Refusé, rien n'est écrit.
    fn change<T>(
        &self,
        apply: impl FnOnce(&mut ExportProfileBook) -> Result<T, ProfileError>,
    ) -> Result<(ExportProfileBook, T), ProfileSaveError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut book = self.load().map_err(ProfileSaveError::Disk)?;
        let changed = apply(&mut book).map_err(ProfileSaveError::Refused)?;
        self.write(&book).map_err(ProfileSaveError::Disk)?;
        Ok((book, changed))
    }

    fn write(&self, book: &ExportProfileBook) -> io::Result<()> {
        let file = FileOut {
            version: FILE_VERSION,
            profiles: book.personals(),
        };
        let text = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
        write_replacing(&self.folder, PROFILES_FILE, TEMP_FILE, &text)
    }

    /// Les entrées contrôlées une à une ; s'il en manque, le fichier d'origine est copié de côté.
    fn read(&self, text: &str) -> ExportProfileBook {
        let file = match serde_json::from_str::<FileIn>(text) {
            Ok(file) if file.version == FILE_VERSION => file,
            _ => return self.set_aside(),
        };
        let count = file.profiles.len();
        let mut book = ExportProfileBook::default();
        for entry in file.profiles {
            if let Ok(profile) = serde_json::from_value::<PersonalProfile>(entry) {
                // Refusée (nom pris, hors bornes, au-delà de 20) : écartée seule.
                let _ = book.add(profile);
            }
        }
        if book.personals().len() < count {
            eprintln!("export : profils invalides écartés");
            let copy = self.folder.join(SET_ASIDE_FILE);
            if fs::copy(self.folder.join(PROFILES_FILE), copy).is_err() {
                eprintln!("export : fichier des profils non copié de côté");
            }
        }
        book
    }

    /// Le fichier entier est inutilisable : mis de côté (au mieux), la liste personnelle repart vide.
    fn set_aside(&self) -> ExportProfileBook {
        eprintln!("export : fichier des profils abîmé, mis de côté");
        let file = self.folder.join(PROFILES_FILE);
        if fs::rename(file, self.folder.join(SET_ASIDE_FILE)).is_err() {
            eprintln!("export : fichier des profils non mis de côté");
        }
        ExportProfileBook::default()
    }
}
