// Le contenu du fichier de réglages (`%APPDATA%\Wouzz\settings.json`) et les règles de sa lecture :
// une valeur hors de ses bornes fait repartir du défaut, sauf les réglages qui se ramènent seuls.

use serde::{Deserialize, Deserializer, Serialize};

use crate::features::camera::domain::bubble_placement::BubblePlace;
use crate::features::export::domain::export_profile_book::is_profile_id;
use crate::features::input::domain::shortcut::ShortcutMap;
use crate::features::recording::MicrophoneEntry;

use super::appearance::Appearance;
use super::camera_appearance::{is_valid_camera_name, is_valid_folder_text};
use super::caption_style::{CaptionStyle, deserialize_tolerant};
use super::preset_book::PresetName;
use super::presets::{Preset, TUTORIAL_PRESET_NAME};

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
    /// Le nom de la caméra choisie pour la bulle (US-016). Facultatif : absent d'un fichier d'avant les
    /// Réglages et tant que la caméra par défaut de Windows est gardée. Même version de format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_device: Option<String>,
    /// Le dossier des vidéos choisi (US-016). Facultatif : absent tant que `Vidéos\Wouzz` est gardé.
    /// Il ne s'écrit que par la boîte « Choisir un dossier » ouverte par le cœur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_folder: Option<String>,
    /// Un réglage d'apparence a changé depuis le choix du préréglage actif (US-017) : « (modifié) ».
    /// Facultatif : absent d'un fichier d'avant les préréglages du créateur. Même version de format.
    #[serde(default, skip_serializing_if = "is_unchecked")]
    pub preset_modified: bool,
    /// Les raccourcis que le créateur a changés (US-018) : seuls ceux qui diffèrent de l'origine. Facultatif :
    /// absent d'un fichier d'avant les raccourcis réglables. Lu sans confiance, action par action : un
    /// raccourci absent ou invalide fait reprendre l'origine pour cette action seule. Même version de format.
    #[serde(default, skip_serializing_if = "ShortcutMap::is_default")]
    pub shortcuts: ShortcutMap,
    /// Le style des sous-titres incrustés (US-034). Facultatif : absent d'un fichier d'avant, et omis
    /// tant qu'il vaut l'origine. Lu avec tolérance : un style abîmé redonne l'origine pour lui seul,
    /// il ne passe jamais par `into_valid` et ne fait donc jamais refuser le fichier. Même version de format.
    #[serde(
        default,
        deserialize_with = "deserialize_tolerant",
        skip_serializing_if = "CaptionStyle::is_default"
    )]
    pub caption_style: CaptionStyle,
    /// Le dernier profil d'export utilisé (US-039). Facultatif : absent d'un fichier d'avant l'export.
    /// Lu avec tolérance : une valeur inconnue est oubliée (« YouTube »), le reste est gardé.
    #[serde(
        default,
        deserialize_with = "text_or_nothing",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_export_profile: Option<String>,
    /// La dernière limite de poids de « Taille maximale », en Mo (US-040). Facultative ; lue avec
    /// tolérance, comme le dernier profil.
    #[serde(
        default,
        deserialize_with = "megabytes_or_nothing",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_export_limit: Option<u32>,
    /// « Vérifier les mises à jour au lancement » (US-041). Actif au départ : absent d'un fichier, il vaut
    /// vrai, et il n'est écrit que coupé. Même version de format.
    #[serde(default = "checked_by_default", skip_serializing_if = "is_checked")]
    pub check_updates_at_startup: bool,
}

/// Le texte lu, ou rien pour une valeur d'un autre type : elle ne fait pas refuser le fichier.
fn text_or_nothing<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_str().map(str::to_string))
}

/// Un nombre entier de Mo, 1 au moins, sinon rien.
fn megabytes_or_nothing<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<u32>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    let megabytes = value.as_u64().and_then(|number| u32::try_from(number).ok());
    Ok(megabytes.filter(|number| *number >= 1))
}

fn is_unchecked(value: &bool) -> bool {
    !*value
}

fn checked_by_default() -> bool {
    true
}

fn is_checked(value: &bool) -> bool {
    *value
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
            camera_device: None,
            video_folder: None,
            preset_modified: false,
            shortcuts: ShortcutMap::default(),
            caption_style: CaptionStyle::default(),
            last_export_profile: None,
            last_export_limit: None,
            check_updates_at_startup: checked_by_default(),
        }
    }
}

impl Settings {
    /// Version ou préréglage inconnus, ou une valeur d'apparence hors de ses bornes : le fichier vient
    /// d'ailleurs ou a été modifié à la main, on repart du défaut en entier (accueil compris) plutôt
    /// que de deviner. Seule la taille de la bulle, modifiable à la main sans rien casser d'autre, est
    /// simplement ramenée entre 120 et 400 px ; un micro aux identifiant ou nom démesurés est ignoré
    /// (micro par défaut), de même qu'un nom de caméra ou un chemin de dossier démesurés (caméra par
    /// défaut, `Vidéos\Wouzz`).
    pub fn or_default_if_invalid(self) -> Self {
        self.into_valid().unwrap_or_default()
    }

    /// Les réglages lus, ou `None` si le fichier est à refuser en entier (voir `or_default_if_invalid`).
    pub fn into_valid(self) -> Option<Self> {
        let is_known = self.version == SETTINGS_VERSION
            && is_preset_name(&self.active_preset)
            && self.appearance.is_within_bounds();
        is_known.then(|| Self {
            camera_bubble: self.camera_bubble.map(BubblePlace::clamped),
            microphone: self.microphone.filter(MicrophoneEntry::is_within_limits),
            camera_device: self.camera_device.filter(|name| is_valid_camera_name(name)),
            video_folder: self.video_folder.filter(|path| is_valid_folder_text(path)),
            last_export_profile: self.last_export_profile.filter(|id| is_profile_id(id)),
            ..self
        })
    }

    /// Le préréglage intégré du nom actif (« Tutoriel » pour un préréglage du créateur).
    pub fn builtin_preset(&self) -> Preset {
        Preset::named(&self.active_preset).unwrap_or_else(Preset::tutorial)
    }
}

/// Le nom du préréglage actif est un nom possible (« Tutoriel » ou celui d'un préréglage du créateur) ;
/// qu'il existe encore dans `presets.json` se vérifie au lancement (`PresetService::settle_active`).
fn is_preset_name(name: &str) -> bool {
    PresetName::parse(name).is_ok_and(|parsed| parsed.as_str() == name)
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
    fn old_settings_without_update_choice_keep_the_check_at_launch() {
        let settings: Settings = serde_json::from_str(OLD_FILE).unwrap();
        assert!(settings.or_default_if_invalid().check_updates_at_startup);
        assert!(Settings::default().check_updates_at_startup);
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
    fn camera_and_folder_with_huge_texts_are_ignored_and_the_rest_is_kept() {
        let settings = Settings {
            camera_device: Some("x".repeat(257)),
            video_folder: Some("D:\\".to_string() + &"a".repeat(300)),
            onboarding_done: true,
            ..Settings::default()
        };
        let read = settings.or_default_if_invalid();
        assert_eq!((read.camera_device, read.video_folder), (None, None));
        assert!(read.onboarding_done);
    }

    #[test]
    fn an_old_or_unknown_export_profile_keeps_the_other_settings() {
        let old: Settings = serde_json::from_str(OLD_FILE).unwrap();
        assert_eq!(old.last_export_profile, None);

        for value in [r#""4k""#, "42", "null"] {
            let text = OLD_FILE.replace('}', &format!(r#","last_export_profile":{value}}}"#));
            let read = serde_json::from_str::<Settings>(&text)
                .unwrap()
                .into_valid()
                .expect("fichier gardé");
            assert_eq!(read.last_export_profile, None, "{value}");
            assert!(read.onboarding_done, "{value}");
        }
        let text = OLD_FILE.replace('}', r#","last_export_profile":"archive"}"#);
        let read = serde_json::from_str::<Settings>(&text).unwrap();
        assert_eq!(
            read.into_valid().unwrap().last_export_profile.as_deref(),
            Some("archive")
        );
    }

    #[test]
    fn the_last_export_limit_is_read_with_tolerance() {
        let old: Settings = serde_json::from_str(OLD_FILE).unwrap();
        assert_eq!(old.last_export_limit, None);

        for (value, expected) in [
            ("25", Some(25)),
            ("0", None),
            ("-5", None),
            ("1.5", None),
            (r#""25""#, None),
            ("99999999999", None),
            ("null", None),
        ] {
            let text = OLD_FILE.replace('}', &format!(r#","last_export_limit":{value}}}"#));
            let read = serde_json::from_str::<Settings>(&text)
                .unwrap()
                .into_valid()
                .expect("fichier gardé");
            assert_eq!(read.last_export_limit, expected, "{value}");
            assert!(read.onboarding_done, "{value}");
        }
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
