// Surveillance de l'espace disque d'un enregistrement : refus au démarrage, arrêt en cours de route.
// La mesure se fait sur un fil à part, sans tenir le verrou de la session : un arrêt déjà en
// cours ne la bloque pas, et elle ne bloque pas le menu.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use super::domain::notice::Notice;
use super::domain::recording_state::DiskLimits;
use super::{DiskSpace, Notifier};

/// Le contrôle de l'espace libre, une fois par seconde.
const CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// Ce qui arrête l'enregistrement quand le disque est plein ; dit si la vidéo a bien été finalisée.
pub type OnFull = Box<dyn FnOnce() -> bool + Send>;

/// Il n'y a pas assez de place pour démarrer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskFull;

/// Mesure l'espace libre et prévient le créateur ; les seuils sont ceux du domaine.
#[derive(Clone)]
pub struct DiskGuard {
    disk: Arc<dyn DiskSpace>,
    notifier: Arc<dyn Notifier>,
    limits: DiskLimits,
    interval: Duration,
}

impl DiskGuard {
    pub fn new(disk: Arc<dyn DiskSpace>, notifier: Arc<dyn Notifier>, limits: DiskLimits) -> Self {
        Self {
            disk,
            notifier,
            limits,
            interval: CHECK_INTERVAL,
        }
    }

    /// Espace entre deux mesures (les tests le réduisent pour ne pas attendre 3 minutes).
    pub fn with_interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    /// Laisse démarrer si le disque de `folder` a assez de place ; sinon prévient et refuse.
    /// Une mesure impossible ne bloque pas l'enregistrement : mieux vaut tenter que se taire.
    pub fn check_start(&self, folder: &Path) -> Result<(), DiskFull> {
        let has_room = self
            .disk
            .free_bytes(folder)
            .is_none_or(|free| self.limits.can_start(free));
        if has_room {
            return Ok(());
        }
        self.notifier.notify(Notice::DiskFullAtStart);
        Err(DiskFull)
    }

    /// Mesure l'espace libre du disque de `folder` chaque seconde. Sous le seuil, appelle
    /// `on_full` (qui arrête l'enregistrement) puis prévient le créateur, seulement si la vidéo
    /// est bien finalisée : le message promet qu'elle est gardée. Abandonner le `DiskWatch`
    /// arrête la surveillance.
    pub fn watch(&self, folder: PathBuf, on_full: OnFull) -> DiskWatch {
        let (cancel, cancelled) = mpsc::channel::<()>();
        let guard = self.clone();
        thread::spawn(move || guard.run_watch(&folder, &cancelled, on_full));
        DiskWatch { _cancel: cancel }
    }

    fn run_watch(&self, folder: &Path, cancelled: &mpsc::Receiver<()>, on_full: OnFull) {
        // Rien n'est jamais envoyé sur ce canal : seule la fermeture de l'émetteur réveille l'attente.
        while cancelled.recv_timeout(self.interval) == Err(RecvTimeoutError::Timeout) {
            let must_stop = self
                .disk
                .free_bytes(folder)
                .is_some_and(|free| self.limits.must_stop(free));
            if must_stop {
                if on_full() {
                    self.notifier.notify(Notice::DiskFullStopped);
                }
                return;
            }
        }
    }
}

/// La surveillance en cours. Abandonner cette valeur l'arrête (le fil se réveille aussitôt).
pub struct DiskWatch {
    _cancel: Sender<()>,
}
