// Réglages de Wouzz : gardés dans `%APPDATA%\Wouzz\settings.json`, ils disent si l'accueil est
// terminé et quel préréglage est actif. Ils ne contiennent rien de la personne.

use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use domain::presets::{Preset, TUTORIAL_PRESET_NAME};
use infrastructure::settings_store::FileSettingsStore;

pub mod domain {
    pub mod onboarding_session;
    pub mod presets;
}

pub mod infrastructure {
    pub mod mic_check;
    pub mod onboarding_window;
    pub mod settings_store;
}

/// Version du format du fichier. Un fichier d'une autre version est ignoré.
pub const SETTINGS_VERSION: u32 = 1;

/// Le contenu du fichier de réglages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub version: u32,
    /// Vrai seulement après « Terminer » à l'accueil : faux, l'accueil s'affiche au lancement.
    pub onboarding_done: bool,
    pub active_preset: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            onboarding_done: false,
            active_preset: TUTORIAL_PRESET_NAME.to_string(),
        }
    }
}

impl Settings {
    /// Version ou préréglage inconnus : le fichier vient d'ailleurs ou a été modifié, on repart du
    /// défaut (accueil compris) plutôt que de deviner.
    pub fn or_default_if_invalid(self) -> Self {
        let is_known =
            self.version == SETTINGS_VERSION && Preset::named(&self.active_preset).is_some();
        if is_known { self } else { Self::default() }
    }

    /// Le préréglage actif ; « Tutoriel » si le nom n'existe plus.
    pub fn preset(&self) -> Preset {
        Preset::named(&self.active_preset).unwrap_or_else(Preset::tutorial)
    }
}

/// Où les réglages sont gardés (fichier en production, dossier temporaire dans les tests).
pub trait SettingsStore: Send + Sync {
    /// Ne plante jamais : fichier absent, illisible ou abîmé ⇒ réglages par défaut.
    fn load(&self) -> Settings;
    fn save(&self, settings: &Settings) -> io::Result<()>;
}

/// Les réglages en cours de Wouzz, lus une fois au lancement. Géré par Tauri : l'accueil
/// demande `is_onboarding_needed` et écrit « Terminer » par `mark_onboarding_done`.
pub struct SettingsService {
    store: Arc<dyn SettingsStore>,
    current: Mutex<Settings>,
}

impl SettingsService {
    pub fn load(store: Arc<dyn SettingsStore>) -> Self {
        let current = Mutex::new(store.load());
        Self { store, current }
    }

    /// Les réglages du fichier `%APPDATA%\Wouzz\settings.json`.
    pub fn load_from_app_data() -> Self {
        Self::load(Arc::new(FileSettingsStore::in_app_data()))
    }

    pub fn is_onboarding_needed(&self) -> bool {
        !self.snapshot().onboarding_done
    }

    pub fn active_preset(&self) -> Preset {
        self.snapshot().preset()
    }

    /// Les effets sont montrés dès le lancement, sauf pendant l'accueil : ils s'allument à
    /// « Terminer » (l'anneau ne suit pas le curseur sur l'accueil).
    pub fn has_effects_at_launch(&self) -> bool {
        !self.is_onboarding_needed() && self.active_preset().has_effects()
    }

    /// Mémorise la fin de l'accueil : écrit d'abord, retient ensuite, pour que l'état en mémoire
    /// ne dise pas « terminé » si le fichier n'a pas pu être écrit.
    pub fn mark_onboarding_done(&self) -> io::Result<()> {
        let mut updated = self.snapshot();
        updated.onboarding_done = true;
        self.store.save(&updated)?;
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(())
    }

    fn snapshot(&self) -> Settings {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
