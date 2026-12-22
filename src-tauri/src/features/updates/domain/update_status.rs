// Où en est la vérification des mises à jour, et ce qu'on conclut d'une version publiée.

use super::app_version::AppVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    /// Rien à dire : pas encore vérifié, ou vérification du lancement impossible.
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(AppVersion),
    Failed,
}

impl UpdateStatus {
    /// Seule une version plus récente que la version installée est annoncée.
    pub fn from_published(installed: AppVersion, published: AppVersion) -> Self {
        if published > installed {
            Self::Available(published)
        } else {
            Self::UpToDate
        }
    }

    pub fn available_version(self) -> Option<AppVersion> {
        match self {
            Self::Available(version) => Some(version),
            _ => None,
        }
    }
}
