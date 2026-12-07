// Les versions sous-titrées des fenêtres de fin : une au plus par fenêtre, en cours de création ou
// créée. La fenêtre ne donne jamais de chemin : le cœur garde ici celui du fichier qu'il a créé pour
// que « Ouvrir la version sous-titrée » le retrouve. Rien ici ne dépend de Tauri.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

enum Version {
    Creating,
    Created(PathBuf),
}

#[derive(Clone, Default)]
pub struct SubtitledVersions {
    versions: Arc<Mutex<HashMap<u32, Version>>>,
}

impl SubtitledVersions {
    /// La création commence pour cette fenêtre. Faux si elle a déjà une version en cours ou créée :
    /// un double clic ne lance pas deux créations.
    pub fn begin(&self, window: u32) -> bool {
        let mut versions = self.versions();
        if versions.contains_key(&window) {
            return false;
        }
        versions.insert(window, Version::Creating);
        true
    }

    /// La création est terminée. Un échec libère la place (le créateur peut recommencer) ; une fenêtre
    /// fermée entre-temps n'est plus suivie, rien n'est gardé.
    pub fn finish(&self, window: u32, created: Option<PathBuf>) {
        let mut versions = self.versions();
        if !versions.contains_key(&window) {
            return;
        }
        match created {
            Some(path) => versions.insert(window, Version::Created(path)),
            None => versions.remove(&window),
        };
    }

    /// Le fichier de la version créée pour cette fenêtre.
    pub fn created_path(&self, window: u32) -> Option<PathBuf> {
        match self.versions().get(&window) {
            Some(Version::Created(path)) => Some(path.clone()),
            _ => None,
        }
    }

    /// La fenêtre est fermée.
    pub fn forget(&self, window: u32) {
        self.versions().remove(&window);
    }

    fn versions(&self) -> MutexGuard<'_, HashMap<u32, Version>> {
        self.versions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
