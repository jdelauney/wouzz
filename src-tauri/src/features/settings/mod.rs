// Réglages de Wouzz : gardés dans `%APPDATA%\Wouzz\settings.json`, ils disent si l'accueil est
// terminé et quel préréglage est actif. Ils ne contiennent rien de la personne.

use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::features::camera::domain::bubble_placement::BubblePlace;
use crate::features::recording::MicrophoneEntry;
use domain::appearance::Appearance;
pub use domain::appearance_state::AppearanceState;
pub use domain::presets::Preset;
use domain::presets::TUTORIAL_PRESET_NAME;
use infrastructure::settings_store::FileSettingsStore;

pub mod domain {
    pub mod appearance;
    pub mod appearance_state;
    pub mod onboarding_session;
    pub mod presets;
}

pub mod infrastructure {
    pub mod appearance_commands;
    pub mod mic_check;
    pub mod onboarding_window;
    pub mod settings_store;
    pub mod settings_window;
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
    /// Où le créateur a laissé la bulle caméra. Facultatif : absent d'un fichier d'avant US-011,
    /// et tant que la bulle n'a pas été déplacée. Le format n'a pas changé de version : un
    /// ancien fichier reste lu tel quel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_bubble: Option<BubblePlace>,
    /// La case « Sous-titres » du menu de l'icône. Facultative : absente d'un fichier d'avant US-012
    /// (décochée), et omise tant qu'elle est décochée. Le format n'a pas changé de version.
    #[serde(default, skip_serializing_if = "is_unchecked")]
    pub captions_enabled: bool,
    /// Le micro choisi dans le panneau (identifiant Windows et nom). Facultatif : absent d'un fichier
    /// d'avant US-029 et tant que le micro par défaut de Windows est gardé. Même version de format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub microphone: Option<MicrophoneEntry>,
    /// Les réglages des effets (US-016). Facultatifs : un fichier d'avant les Réglages n'en a pas et
    /// prend les valeurs du « Tutoriel ». Même version de format.
    #[serde(default)]
    pub appearance: Appearance,
}

fn is_unchecked(value: &bool) -> bool {
    !*value
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            onboarding_done: false,
            active_preset: TUTORIAL_PRESET_NAME.to_string(),
            camera_bubble: None,
            captions_enabled: false,
            microphone: None,
            appearance: Preset::tutorial().appearance(),
        }
    }
}

impl Settings {
    /// Version ou préréglage inconnus : le fichier vient d'ailleurs ou a été modifié, on repart du
    /// défaut (accueil compris) plutôt que de deviner. Seule la taille de la bulle, modifiable à la
    /// main sans rien casser d'autre, est simplement ramenée entre 120 et 400 px ; un micro aux
    /// identifiant ou nom démesurés est ignoré (micro par défaut) ; chaque réglage d'apparence est
    /// ramené dans ses bornes.
    pub fn or_default_if_invalid(self) -> Self {
        let is_known =
            self.version == SETTINGS_VERSION && Preset::named(&self.active_preset).is_some();
        if !is_known {
            return Self::default();
        }
        Self {
            camera_bubble: self.camera_bubble.map(BubblePlace::clamped),
            microphone: self.microphone.filter(MicrophoneEntry::is_within_limits),
            appearance: self.appearance.clamped(),
            ..self
        }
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
    /// Une écriture à la fois : copie, écriture et remplacement se font sous ce verrou, pour que deux
    /// `save_*` simultanés ne s'écrasent pas. `current` n'est jamais tenu pendant l'écriture disque.
    writing: Mutex<()>,
    /// Les réglages d'apparence en cours : le calque les relit, les Réglages les changent. Ils
    /// peuvent être en avance sur `current.appearance` entre deux fins de geste.
    appearance: AppearanceState,
}

impl SettingsService {
    pub fn load(store: Arc<dyn SettingsStore>) -> Self {
        let settings = store.load();
        let appearance = AppearanceState::new(settings.appearance);
        Self {
            store,
            current: Mutex::new(settings),
            writing: Mutex::new(()),
            appearance,
        }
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
        self.update(|settings| settings.onboarding_done = true)
    }

    pub fn camera_bubble(&self) -> Option<BubblePlace> {
        self.snapshot().camera_bubble
    }

    /// Garde la place de la bulle. Appelé une seule fois à la fin d'un déplacement ou d'une série
    /// de crans de molette, jamais à chaque pixel : le disque est lent.
    pub fn save_camera_bubble(&self, place: BubblePlace) -> io::Result<()> {
        self.update(|settings| settings.camera_bubble = Some(place.clamped()))
    }

    pub fn captions_enabled(&self) -> bool {
        self.snapshot().captions_enabled
    }

    /// Garde l'état de la case « Sous-titres » : écrit d'abord, retient ensuite.
    pub fn save_captions_enabled(&self, is_enabled: bool) -> io::Result<()> {
        self.update(|settings| settings.captions_enabled = is_enabled)
    }

    pub fn microphone(&self) -> Option<MicrophoneEntry> {
        self.snapshot().microphone
    }

    /// Garde le micro choisi (`None` : le micro par défaut de Windows) : écrit d'abord, retient ensuite.
    pub fn save_microphone(&self, microphone: Option<MicrophoneEntry>) -> io::Result<()> {
        self.update(|settings| settings.microphone = microphone)
    }

    /// Les réglages d'apparence en cours, à partager avec le calque.
    pub fn appearance_state(&self) -> AppearanceState {
        self.appearance.clone()
    }

    /// Garde les réglages d'apparence en cours dans le fichier. Appelé à la fin d'un geste (curseur
    /// relâché, pastille cliquée, « Rétablir »), jamais à chaque valeur du curseur : le disque est lent.
    pub fn save_appearance(&self) -> io::Result<()> {
        let appearance = self.appearance.current();
        self.update(|settings| settings.appearance = appearance)
    }

    /// Écrit d'abord, retient ensuite : si le fichier ne peut pas être écrit, la mémoire reste telle quelle.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        change(&mut updated);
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

#[cfg(test)]
mod tests {
    use super::*;

    const OLD_FILE: &str = r#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel"}"#;

    #[test]
    fn old_settings_without_microphone_are_read_with_the_default_microphone() {
        let settings: Settings = serde_json::from_str(OLD_FILE).unwrap();
        let settings = settings.or_default_if_invalid();
        assert!(settings.onboarding_done);
        assert_eq!(settings.microphone, None);
    }

    #[test]
    fn microphone_is_kept_when_within_limits() {
        let settings = Settings {
            microphone: Some(MicrophoneEntry {
                id: "{0.0.1.00000000}.{usb}".to_string(),
                name: "Rode NT-USB".to_string(),
            }),
            ..Settings::default()
        };
        assert_eq!(settings.clone().or_default_if_invalid(), settings);
    }

    #[test]
    fn microphone_with_a_huge_name_is_ignored() {
        let settings = Settings {
            microphone: Some(MicrophoneEntry {
                id: "usb".to_string(),
                name: "x".repeat(10_000),
            }),
            onboarding_done: true,
            ..Settings::default()
        };
        let read = settings.or_default_if_invalid();
        assert_eq!(read.microphone, None);
        assert!(read.onboarding_done);
    }
}
