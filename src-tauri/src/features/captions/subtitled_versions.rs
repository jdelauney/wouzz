// Les versions sous-titrées des fenêtres de fin : une au plus par fenêtre, en cours de création ou
// créée. La fenêtre ne donne jamais de chemin : le cœur garde ici celui du fichier qu'il a créé pour
// que « Ouvrir la version sous-titrée » le retrouve. Rien ici ne dépend de Tauri.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

enum Version {
    /// En création : le drapeau d'arrêt que la création surveille, et l'avancement annoncé (0 à 100).
    Creating {
        cancel: Arc<AtomicBool>,
        percent: u8,
    },
    Created(PathBuf),
}

#[derive(Clone, Default)]
pub struct SubtitledVersions {
    versions: Arc<Mutex<HashMap<u32, Version>>>,
}

impl SubtitledVersions {
    /// La création commence pour cette fenêtre. Rend le drapeau d'arrêt à surveiller ; `None` si elle a
    /// déjà une version en cours ou créée : un double clic ne lance pas deux créations.
    pub fn begin(&self, window: u32) -> Option<Arc<AtomicBool>> {
        let mut versions = self.versions();
        if versions.contains_key(&window) {
            return None;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let creating = Version::Creating {
            cancel: Arc::clone(&cancel),
            percent: 0,
        };
        versions.insert(window, creating);
        Some(cancel)
    }

    /// L'avancement de la création (0 à 100). Vrai seulement quand le pourcentage a changé : sans
    /// changement visible, personne n'est prévenu.
    pub fn progress(&self, window: u32, percent: u8) -> bool {
        let percent = percent.min(100);
        match self.versions().get_mut(&window) {
            Some(Version::Creating { percent: known, .. }) if *known != percent => {
                *known = percent;
                true
            }
            _ => false,
        }
    }

    /// « Annuler » : le drapeau d'arrêt se lève. Faux quand aucune création ne tourne pour cette fenêtre.
    pub fn cancel(&self, window: u32) -> bool {
        match self.versions().get(&window) {
            Some(Version::Creating { cancel, .. }) => {
                cancel.store(true, Ordering::Relaxed);
                true
            }
            _ => false,
        }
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

    /// Une création tourne pour cette fenêtre.
    pub fn is_creating(&self, window: u32) -> bool {
        matches!(self.versions().get(&window), Some(Version::Creating { .. }))
    }

    /// Le fichier de la version créée pour cette fenêtre.
    pub fn created_path(&self, window: u32) -> Option<PathBuf> {
        match self.versions().get(&window) {
            Some(Version::Created(path)) => Some(path.clone()),
            _ => None,
        }
    }

    /// La fenêtre est fermée : une création en cours s'arrête (plus personne pour la suivre ni pour
    /// ouvrir son résultat), son fichier de travail est effacé par la création elle-même.
    pub fn forget(&self, window: u32) {
        self.cancel(window);
        self.versions().remove(&window);
    }

    fn versions(&self) -> MutexGuard<'_, HashMap<u32, Version>> {
        self.versions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_is_announced_only_when_the_percent_changes() {
        let versions = SubtitledVersions::default();
        assert!(versions.begin(1).is_some());

        assert!(versions.progress(1, 10));
        assert!(!versions.progress(1, 10), "même pourcentage : rien à dire");
        assert!(versions.progress(1, 11));
        assert!(!versions.progress(2, 50), "fenêtre inconnue");
    }

    #[test]
    fn cancel_and_close_raise_the_stop_flag_of_a_running_creation() {
        let versions = SubtitledVersions::default();
        let by_button = versions.begin(1).expect("création");
        let by_closing = versions.begin(2).expect("création");

        assert!(versions.cancel(1));
        versions.forget(2);

        assert!(by_button.load(Ordering::Relaxed));
        assert!(by_closing.load(Ordering::Relaxed), "fermer = annuler");
        assert!(!versions.cancel(3), "rien ne tourne pour cette fenêtre");
    }
}
