// Les exports des fenêtres de fin : un seul à la fois dans toute l'application, du choix du profil à
// la fin de l'encodage ; les fichiers déjà créés sont gardés par fenêtre. La page ne donne jamais de
// chemin : le cœur garde ici celui du fichier créé, pour « Ouvrir la vidéo exportée ».
// Rien ici ne dépend de Tauri.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// L'export qui occupe la place : sa fenêtre et le drapeau d'arrêt qu'il surveille.
struct Running {
    window: u32,
    cancel: Arc<AtomicBool>,
    /// La fenêtre est fermée : le résultat ne sera plus gardé.
    is_closed: bool,
    /// Le choix et l'outil sont passés : la vidéo s'encode, fermer la fenêtre ferait perdre ce travail.
    is_encoding: bool,
}

#[derive(Default)]
struct Jobs {
    running: Option<Running>,
    done: HashMap<u32, PathBuf>,
}

#[derive(Clone, Default)]
pub struct ExportJobs {
    jobs: Arc<Mutex<Jobs>>,
}

impl ExportJobs {
    /// Prend la place pour cette fenêtre. Rend le drapeau d'arrêt ; `None` si un export est déjà en
    /// préparation ou en cours, quelle que soit sa fenêtre.
    pub fn begin(&self, window: u32) -> Option<Arc<AtomicBool>> {
        let mut jobs = self.jobs();
        if jobs.running.is_some() {
            return None;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        jobs.running = Some(Running {
            window,
            cancel: Arc::clone(&cancel),
            is_closed: false,
            is_encoding: false,
        });
        Some(cancel)
    }

    pub fn is_running(&self, window: u32) -> bool {
        matches!(&self.jobs().running, Some(running) if running.window == window)
    }

    /// L'encodage de cette fenêtre commence.
    pub fn start_encoding(&self, window: u32) {
        if let Some(running) = self.jobs().running.as_mut()
            && running.window == window
        {
            running.is_encoding = true;
        }
    }

    /// Une vidéo s'encode pour cette fenêtre et personne n'a demandé l'arrêt : la fermer demande
    /// d'abord confirmation. Le choix du profil et le téléchargement de l'outil n'en demandent pas.
    pub fn is_encoding(&self, window: u32) -> bool {
        matches!(&self.jobs().running, Some(running) if running.window == window
            && running.is_encoding
            && !running.cancel.load(Ordering::Relaxed))
    }

    /// « Annuler » : le drapeau d'arrêt se lève, si l'export en cours est celui de cette fenêtre.
    pub fn cancel(&self, window: u32) {
        if let Some(running) = &self.jobs().running
            && running.window == window
        {
            running.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// L'export de cette fenêtre est terminé (ou abandonné) : la place se libère. Sans fichier créé,
    /// celui d'un export précédent reste ouvrable.
    pub fn finish(&self, window: u32, created: Option<PathBuf>) {
        let mut jobs = self.jobs();
        let Some(running) = jobs.running.take_if(|running| running.window == window) else {
            return;
        };
        if let Some(path) = created.filter(|_| !running.is_closed) {
            jobs.done.insert(window, path);
        }
    }

    pub fn exported_path(&self, window: u32) -> Option<PathBuf> {
        self.jobs().done.get(&window).cloned()
    }

    /// La fenêtre est fermée : son export s'arrête et efface son fichier de travail. La place n'est
    /// libérée qu'à la fin réelle de cet arrêt (`finish`).
    pub fn forget(&self, window: u32) {
        self.cancel(window);
        let mut jobs = self.jobs();
        jobs.done.remove(&window);
        if let Some(running) = jobs.running.as_mut()
            && running.window == window
        {
            running.is_closed = true;
        }
    }

    fn jobs(&self) -> MutexGuard<'_, Jobs> {
        self.jobs.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_export_at_a_time_in_the_whole_application() {
        let exports = ExportJobs::default();
        assert!(exports.begin(1).is_some());

        assert!(exports.begin(1).is_none(), "la même fenêtre");
        assert!(exports.begin(2).is_none(), "une autre fenêtre");
        exports.cancel(2);
        exports.finish(2, None);
        assert!(exports.is_running(1), "la fenêtre 2 ne touche à rien");

        exports.finish(1, Some(PathBuf::from("Tuto (YouTube).mp4")));
        assert!(exports.begin(2).is_some());
        // Un choix refermé sans exporter garde le fichier déjà créé.
        exports.finish(2, None);
        assert!(exports.exported_path(1).is_some());
    }

    #[test]
    fn closing_asks_first_only_while_the_video_is_encoding() {
        let exports = ExportJobs::default();
        assert!(exports.begin(1).is_some());
        assert!(!exports.is_encoding(1), "choix du profil ou téléchargement");

        exports.start_encoding(2);
        assert!(!exports.is_encoding(1), "une autre fenêtre");
        exports.start_encoding(1);
        assert!(exports.is_encoding(1));
        assert!(!exports.is_encoding(2));

        exports.cancel(1);
        assert!(!exports.is_encoding(1), "arrêt déjà demandé");
        exports.finish(1, None);
        assert!(!exports.is_encoding(1));
    }

    #[test]
    fn closing_the_window_cancels_its_export_and_keeps_the_place_until_it_stops() {
        let exports = ExportJobs::default();
        let cancel = exports.begin(1).expect("export");

        exports.forget(1);

        assert!(cancel.load(Ordering::Relaxed), "fermer = annuler");
        assert!(exports.begin(2).is_none(), "l'arrêt n'est pas fini");
        exports.finish(1, Some(PathBuf::from("Tuto (YouTube).mp4")));
        assert_eq!(exports.exported_path(1), None, "fenêtre oubliée");
        assert!(exports.begin(2).is_some());
    }
}
