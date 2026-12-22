// Les exports des fenêtres de fin : un à la fois par fenêtre, en cours ou terminé. La page ne donne
// jamais de chemin : le cœur garde ici celui du fichier créé, pour « Ouvrir la vidéo exportée ».
// Rien ici ne dépend de Tauri.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

enum Job {
    /// En cours : le drapeau d'arrêt que l'export surveille.
    Running(Arc<AtomicBool>),
    Done(PathBuf),
}

#[derive(Clone, Default)]
pub struct ExportJobs {
    jobs: Arc<Mutex<HashMap<u32, Job>>>,
}

impl ExportJobs {
    /// L'export commence pour cette fenêtre. Rend le drapeau d'arrêt ; `None` s'il y en a déjà un en
    /// cours. Après un export terminé, un nouveau est permis.
    pub fn begin(&self, window: u32) -> Option<Arc<AtomicBool>> {
        let mut jobs = self.jobs();
        if matches!(jobs.get(&window), Some(Job::Running(_))) {
            return None;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        jobs.insert(window, Job::Running(Arc::clone(&cancel)));
        Some(cancel)
    }

    pub fn is_running(&self, window: u32) -> bool {
        matches!(self.jobs().get(&window), Some(Job::Running(_)))
    }

    /// « Annuler » : le drapeau d'arrêt se lève, s'il y a un export en cours.
    pub fn cancel(&self, window: u32) {
        if let Some(Job::Running(cancel)) = self.jobs().get(&window) {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    /// L'export est terminé ; une fenêtre fermée entre-temps n'est plus suivie.
    pub fn finish(&self, window: u32, created: Option<PathBuf>) {
        let mut jobs = self.jobs();
        if !jobs.contains_key(&window) {
            return;
        }
        match created {
            Some(path) => jobs.insert(window, Job::Done(path)),
            None => jobs.remove(&window),
        };
    }

    pub fn exported_path(&self, window: u32) -> Option<PathBuf> {
        match self.jobs().get(&window) {
            Some(Job::Done(path)) => Some(path.clone()),
            _ => None,
        }
    }

    /// La fenêtre est fermée : l'export en cours s'arrête et efface son fichier de travail.
    pub fn forget(&self, window: u32) {
        self.cancel(window);
        self.jobs().remove(&window);
    }

    fn jobs(&self) -> MutexGuard<'_, HashMap<u32, Job>> {
        self.jobs.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_export_at_a_time_and_closing_the_window_cancels_it() {
        let exports = ExportJobs::default();
        let cancel = exports.begin(1).expect("export");

        assert!(exports.begin(1).is_none(), "un seul à la fois");
        exports.forget(1);
        exports.finish(1, Some(PathBuf::from("Tuto (YouTube).mp4")));

        assert!(cancel.load(Ordering::Relaxed), "fermer = annuler");
        assert_eq!(exports.exported_path(1), None, "fenêtre oubliée");
        assert!(exports.begin(1).is_some());
    }
}
