// Ce que le prompteur garde : le texte du créateur et la position de lecture. Les préférences (vitesse,
// taille du texte, couleurs…) sont à part (`prompter_preferences`). Les bornes sont celles de la spec de
// US-036 ; le cœur les revérifie à chaque écriture et à chaque lecture, l'interface ne fait que les répéter.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::prompter_progress::PrompterProgress;

/// Longueur maximale du texte, en caractères Unicode (pas en octets).
pub const MAX_TEXT_CHARS: usize = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrompterDocument {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub progress: PrompterProgress,
}

/// Pourquoi un document est refusé. Le message est celui que voit le créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentError {
    TextTooLong,
    /// Ce que la page a envoyé n'est pas un document (pas un objet, texte absent ou pas une chaîne).
    Unreadable,
}

impl fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TextTooLong => "Le texte dépasse 20 000 caractères.",
            Self::Unreadable => "Le texte n'a pas pu être lu. Il reste affiché : réessayez.",
        })
    }
}

impl PrompterDocument {
    /// Seul un texte trop long est refusé : la position de lecture n'est qu'un confort, elle ne doit
    /// jamais coûter le texte (voir `with_valid_progress`).
    pub fn validate(&self) -> Result<(), DocumentError> {
        if self.text.chars().count() > MAX_TEXT_CHARS {
            return Err(DocumentError::TextTooLong);
        }
        Ok(())
    }

    /// Le même document, la position remise à zéro si elle est hors bornes.
    pub fn with_valid_progress(mut self) -> Self {
        if !self.progress.is_valid() {
            self.progress = PrompterProgress::default();
        }
        self
    }

    /// Lit le document envoyé par la page : une position mal formée ou hors bornes repart de zéro, le
    /// texte est gardé ; seul un texte trop long ou qui n'est pas une chaîne est refusé.
    pub fn from_page(value: serde_json::Value) -> Result<Self, DocumentError> {
        let serde_json::Value::Object(mut fields) = value else {
            return Err(DocumentError::Unreadable);
        };
        let Some(serde_json::Value::String(text)) = fields.remove("text") else {
            return Err(DocumentError::Unreadable);
        };
        let document = Self {
            text,
            progress: PrompterProgress::from_untrusted(fields.remove("progress")),
        };
        document.validate()?;
        Ok(document)
    }

    /// Lecture sans confiance d'un fichier, ancien format compris (`speedWpm` et `textSize` sont ignorés,
    /// sans `progress` la position repart de zéro). Le texte n'est jamais perdu ; seul un texte trop long
    /// ou qui n'est pas une chaîne rend `None` (le fichier reste alors tel quel).
    pub fn from_untrusted(value: serde_json::Value) -> Option<Self> {
        let serde_json::Value::Object(mut fields) = value else {
            return None;
        };
        let text = match fields.remove("text") {
            None => String::new(),
            Some(serde_json::Value::String(text)) => text,
            Some(_) => return None,
        };
        let document = Self {
            text,
            progress: PrompterProgress::from_untrusted(fields.remove("progress")),
        };
        (document.text.chars().count() <= MAX_TEXT_CHARS).then_some(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &str) -> Option<PrompterDocument> {
        PrompterDocument::from_untrusted(serde_json::from_str(json).unwrap())
    }

    #[test]
    fn default_document_is_valid_and_empty() {
        let origin = PrompterDocument::default();
        assert_eq!(origin.validate(), Ok(()));
        assert_eq!(origin.text, "");
        assert_eq!(origin.progress, PrompterProgress::default());
    }

    #[test]
    fn text_is_counted_in_characters_not_bytes() {
        let accents = "é".repeat(MAX_TEXT_CHARS);
        let mut document = PrompterDocument {
            text: accents,
            ..Default::default()
        };
        assert_eq!(document.validate(), Ok(()));
        document.text.push('é');
        assert_eq!(document.validate(), Err(DocumentError::TextTooLong));
    }

    #[test]
    fn old_file_with_speed_and_size_keeps_the_text() {
        let document = read(r#"{"text":"Bonjour","speedWpm":160,"textSize":48}"#).unwrap();
        assert_eq!(document.text, "Bonjour");
        assert_eq!(document.progress, PrompterProgress::default());
    }

    #[test]
    fn damaged_progress_resets_without_touching_the_text() {
        for progress in [
            r#"{"wordIndex":-1}"#,
            r#""pas une position""#,
            r#"{"wordIndex":3,"contextSnippet":["a","b","c","d","e","f","g","h","i"],"contextOffset":0,"sectionTitle":""}"#,
            r#"{"wordIndex":3,"contextSnippet":[],"contextOffset":5,"sectionTitle":""}"#,
        ] {
            let document =
                read(&format!(r#"{{"text":"Mon texte","progress":{progress}}}"#)).unwrap();
            assert_eq!(document.text, "Mon texte", "{progress}");
            assert_eq!(document.progress, PrompterProgress::default(), "{progress}");
        }
    }

    #[test]
    fn valid_progress_is_kept() {
        let document = read(
            r#"{"text":"a b c","progress":{"wordIndex":2,"contextSnippet":["a","b","c"],"contextOffset":2,"sectionTitle":"Intro"}}"#,
        )
        .unwrap();
        assert_eq!(document.progress.word_index, 2);
        assert_eq!(document.progress.section_title, "Intro");
    }

    #[test]
    fn a_text_that_is_not_a_string_or_a_non_object_is_not_a_document() {
        assert!(read(r#"{"text":42}"#).is_none());
        assert!(read("[1,2]").is_none());
    }
}
