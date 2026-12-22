// Ce que le créateur choisit dans la fenêtre d'export : un profil, des réglages ajustés pour cette fois
// et la vidéo à exporter. La page envoie des mots et des valeurs de listes fermées, jamais un chemin ni
// un argument : tout le reste est refusé.

use serde::Deserialize;
use serde_json::Value;

use super::export_profile::ExportProfile;
use super::export_profile_book::ExportProfileBook;
use super::profile_settings::{ExportRecipe, ProfileSettings};

/// La vidéo d'origine, ou sa version sous-titrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportSource {
    Original,
    Subtitled,
}

/// Ce que la page envoie en cliquant « Exporter ».
#[derive(Deserialize)]
pub struct ChoiceRequest {
    pub profile: String,
    pub source: String,
    /// Les réglages ajustés ; absent : le profil tel quel.
    pub settings: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportChoice {
    pub profile_id: String,
    pub recipe: ExportRecipe,
    pub source: ExportSource,
}

/// Les réglages reçus de la page ; `None` pour toute valeur hors des listes.
pub fn parse_settings(value: Value) -> Option<ProfileSettings> {
    serde_json::from_value::<ProfileSettings>(value)
        .ok()
        .filter(ProfileSettings::is_within_bounds)
}

impl ExportChoice {
    /// `None` : profil, réglages ou vidéo inconnus, ou version sous-titrée demandée sans qu'il y en ait.
    pub fn parse(
        book: &ExportProfileBook,
        request: ChoiceRequest,
        has_subtitled: bool,
    ) -> Option<Self> {
        let source = match request.source.as_str() {
            "original" => ExportSource::Original,
            "subtitled" if has_subtitled => ExportSource::Subtitled,
            _ => return None,
        };
        let profile = book.find(&request.profile)?;
        let adjusted = match request.settings {
            Some(value) => Some(parse_settings(value)?),
            None => None,
        };
        let recipe = profile.recipe(adjusted);
        // « Taille maximale » sans limite n'aurait rien à respecter.
        if profile.base == ExportProfile::MAX_SIZE && recipe.limit.is_none() {
            return None;
        }
        Some(Self {
            recipe,
            profile_id: profile.id,
            source,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn parse(profile: &str, source: &str, settings: Option<Value>) -> Option<ExportChoice> {
        let request = ChoiceRequest {
            profile: profile.to_string(),
            source: source.to_string(),
            settings,
        };
        ExportChoice::parse(&ExportProfileBook::default(), request, true)
    }

    #[test]
    fn unknown_words_and_values_are_refused() {
        let choice = parse("light", "subtitled", None).expect("choix");
        assert_eq!(choice.profile_id, "light");
        assert_eq!(choice.source, ExportSource::Subtitled);

        assert_eq!(parse("4k", "original", None), None);
        assert_eq!(parse("light", "C:\\a.mp4", None), None);
        for settings in [
            json!({"definition": "4k", "quality": 1, "sound": "normal"}),
            json!({"definition": "720p", "quality": 8, "sound": "normal"}),
            json!({"definition": "720p", "quality": 1, "sound": "-y"}),
            json!("-y"),
        ] {
            assert_eq!(parse("light", "original", Some(settings)), None);
        }
    }

    #[test]
    fn the_maximum_size_profile_needs_a_limit_of_one_megabyte_at_least() {
        let settings = |limit: Value| json!({"definition": "original", "quality": 6, "sound": "normal", "max_megabytes": limit});
        let choice = parse("max-size", "original", Some(settings(json!(25)))).expect("choix");
        assert_eq!(
            choice.recipe.limit.map(|limit| limit.max_bytes()),
            Some(25_000_000)
        );

        assert_eq!(parse("max-size", "original", None), None);
        for limit in [json!(null), json!(0), json!(-5), json!(1.5), json!("25")] {
            let parsed = parse("max-size", "original", Some(settings(limit.clone())));
            assert_eq!(parsed, None, "{limit}");
        }
    }

    #[test]
    fn adjusted_settings_serve_this_export_under_the_profile_name() {
        let settings = json!({"definition": "720p", "quality": 3, "sound": "high"});
        let recipe = parse("light", "original", Some(settings))
            .expect("choix")
            .recipe;
        assert_eq!((recipe.label.as_str(), recipe.crf), ("Léger", 24));
        assert!(recipe.encoder_arguments.contains(&"slow"));
        assert!(recipe.audio_arguments.contains(&"384k"));
    }
}
