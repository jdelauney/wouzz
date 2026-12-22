// Savoir qu'une nouvelle version de Wouzz est publiée (US-041). Wouzz l'annonce et mène à sa page de
// téléchargement : il ne télécharge et n'installe rien. Le domaine (numéro de version, états) ne
// dépend ni de Windows ni de Tauri ; la lecture chez GitHub et les commandes sont dans `infrastructure`.

use std::sync::{Mutex, MutexGuard, PoisonError};

use domain::app_version::AppVersion;
use domain::update_status::UpdateStatus;

pub mod domain {
    pub mod app_version;
    pub mod update_status;
}

pub mod infrastructure {
    pub mod github_release;
    pub mod update_commands;
}

/// D'où vient le numéro de la dernière version publiée. `None` : impossible de le savoir.
pub trait ReleaseSource: Send + Sync {
    fn latest_version(&self) -> Option<AppVersion>;
}

/// Qui demande la vérification : elle reste muette au lancement, elle répond toujours au créateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckOrigin {
    Launch,
    OnDemand,
}

#[derive(Default)]
struct CheckState {
    status: UpdateStatus,
    /// Le créateur attend la réponse de la vérification en cours.
    is_awaited: bool,
}

/// Vérifie les mises à jour, une seule fois à la fois, et garde le résultat en mémoire.
pub struct UpdateService {
    installed: AppVersion,
    source: Box<dyn ReleaseSource>,
    state: Mutex<CheckState>,
}

impl UpdateService {
    pub fn new(installed: AppVersion, source: Box<dyn ReleaseSource>) -> Self {
        Self {
            installed,
            source,
            state: Mutex::default(),
        }
    }

    pub fn installed_version(&self) -> AppVersion {
        self.installed
    }

    pub fn status(&self) -> UpdateStatus {
        self.state().status
    }

    /// Attend le réseau : à appeler hors du fil principal. Si une vérification est déjà en cours,
    /// rend `Checking` sans en lancer une seconde.
    pub fn check(&self, origin: CheckOrigin) -> UpdateStatus {
        if !self.begin(origin) {
            return UpdateStatus::Checking;
        }
        // Aucun verrou pendant la demande : le panneau lit l'état sans attendre le réseau.
        let published = self.source.latest_version();
        self.finish(published)
    }

    /// Faux si une vérification est en cours ; une demande du créateur la rend alors bavarde.
    fn begin(&self, origin: CheckOrigin) -> bool {
        let mut state = self.state();
        let is_asked = origin == CheckOrigin::OnDemand;
        if state.status == UpdateStatus::Checking {
            state.is_awaited |= is_asked;
            return false;
        }
        state.status = UpdateStatus::Checking;
        state.is_awaited = is_asked;
        true
    }

    fn finish(&self, published: Option<AppVersion>) -> UpdateStatus {
        let mut state = self.state();
        state.status = match published {
            Some(version) => UpdateStatus::from_published(self.installed, version),
            None if state.is_awaited => UpdateStatus::Failed,
            None => UpdateStatus::Idle,
        };
        state.status
    }

    fn state(&self) -> MutexGuard<'_, CheckState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
