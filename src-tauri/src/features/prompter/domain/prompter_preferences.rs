// Les préférences du prompteur, partagées par les Réglages et la fenêtre « prompter » : apparence et
// lecture. Valeurs d'origine = celles du projet « prompter ». Le cœur lit sans confiance : une valeur
// hors bornes, un texte de style dangereux ou un JSON illisible est refusé en entier, les anciennes
// préférences restent. Domaine pur : sans disque ni fenêtre.

use serde::{Deserialize, Serialize};

use super::prompter_appearance::PrompterAppearance;
use super::prompter_check::PreferencesError;
use super::prompter_playback::PrompterPlayback;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PrompterPreferences {
    pub appearance: PrompterAppearance,
    pub playback: PrompterPlayback,
}

impl PrompterPreferences {
    pub fn validate(&self) -> Result<(), PreferencesError> {
        self.appearance.validate()?;
        self.playback.validate()
    }

    /// Lit des préférences venues de la page ou du fichier, puis les vérifie.
    pub fn from_untrusted(value: serde_json::Value) -> Result<Self, PreferencesError> {
        let preferences: Self =
            serde_json::from_value(value).map_err(|_| PreferencesError::Unreadable)?;
        preferences.validate()?;
        Ok(preferences)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(
        change: impl FnOnce(&mut serde_json::Value),
    ) -> Result<PrompterPreferences, PreferencesError> {
        let mut value = serde_json::to_value(PrompterPreferences::default()).unwrap();
        change(&mut value);
        PrompterPreferences::from_untrusted(value)
    }

    #[test]
    fn origin_is_valid_and_speaks_camel_case() {
        let origin = PrompterPreferences::default();
        assert_eq!(origin.validate(), Ok(()));
        let json = serde_json::to_value(&origin).unwrap();
        assert_eq!(json["appearance"]["fontFamily"], "Inter");
        assert_eq!(json["appearance"]["windowOpacity"], 1.0);
        assert_eq!(
            json["playback"]["verticalLayers"]["band"]["blendMode"],
            "overlay"
        );
        assert_eq!(json["playback"]["verticalLayers"]["band"]["height"], 10.0);
        assert_eq!(json["playback"]["highlight"]["textOnFill"], "auto");
    }

    #[test]
    fn opacity_missing_from_an_old_file_is_full() {
        let preferences = with(|value| {
            value["appearance"]
                .as_object_mut()
                .unwrap()
                .remove("windowOpacity");
        })
        .unwrap();
        assert_eq!(preferences.appearance.window_opacity, 1.0);
    }

    #[test]
    fn background_and_text_opacity_are_read_back() {
        let preferences = with(|v| {
            v["appearance"]["backgroundOpacity"] = 0.3.into();
            v["appearance"]["textOpacity"] = 0.7.into();
        })
        .unwrap();
        assert_eq!(preferences.appearance.background_opacity, 0.3);
        assert_eq!(preferences.appearance.text_opacity, 0.7);
    }

    #[test]
    fn an_old_file_without_the_new_opacities_keeps_its_other_values() {
        let preferences = with(|v| {
            let appearance = v["appearance"].as_object_mut().unwrap();
            appearance.remove("backgroundOpacity");
            appearance.remove("textOpacity");
            appearance["fontSize"] = 72.into();
            appearance["windowOpacity"] = 0.6.into();
        })
        .unwrap();
        assert_eq!(preferences.appearance.background_opacity, 1.0);
        assert_eq!(preferences.appearance.text_opacity, 1.0);
        assert_eq!(preferences.appearance.font_size, 72.0);
        assert_eq!(preferences.appearance.window_opacity, 0.6);
    }

    #[test]
    fn out_of_bounds_opacities_are_refused_with_their_name() {
        let refused = |change: fn(&mut serde_json::Value)| with(change).unwrap_err().to_string();
        assert!(
            refused(|v| v["appearance"]["backgroundOpacity"] = (-0.1).into())
                .contains("Opacité du fond")
        );
        assert!(
            refused(|v| v["appearance"]["backgroundOpacity"] = 1.1.into())
                .contains("Opacité du fond")
        );
        assert!(
            refused(|v| v["appearance"]["textOpacity"] = 0.1.into()).contains("Opacité du texte")
        );
        assert!(with(|v| v["appearance"]["backgroundOpacity"] = 0.into()).is_ok());
        assert!(with(|v| v["appearance"]["textOpacity"] = 0.2.into()).is_ok());
    }

    #[test]
    fn out_of_bounds_values_are_refused() {
        let refused = |change: fn(&mut serde_json::Value)| with(change).is_err();
        assert!(refused(|v| v["appearance"]["fontSize"] = 900.into()));
        assert!(refused(|v| v["appearance"]["windowOpacity"] = 0.1.into()));
        assert!(refused(|v| v["appearance"]["maxLines"] = 0.into()));
        assert!(refused(|v| v["playback"]["wpm"] = 10.into()));
        assert!(refused(|v| v["playback"]["countdownSec"] = 11.into()));
        assert!(refused(
            |v| v["playback"]["granularity"] = "paragraphe".into()
        ));
    }

    #[test]
    fn bounds_themselves_are_accepted() {
        assert!(with(|v| v["appearance"]["windowOpacity"] = 0.2.into()).is_ok());
        assert!(with(|v| v["appearance"]["fontSize"] = 400.into()).is_ok());
        assert!(with(|v| v["playback"]["wpm"] = 600.into()).is_ok());
    }

    #[test]
    fn dangerous_style_text_is_refused() {
        for bad in ["", "   ", "red;}body{", "url(<x>)", "a\nb", &"x".repeat(65)] {
            assert!(
                with(|v| v["appearance"]["background"] = bad.into()).is_err(),
                "{bad:?}"
            );
        }
        assert!(with(|v| v["appearance"]["fontFamily"] = "y".repeat(101).into()).is_err());
        assert!(with(|v| v["appearance"]["fontFamily"] = "Segoe UI".into()).is_ok());
    }
}
