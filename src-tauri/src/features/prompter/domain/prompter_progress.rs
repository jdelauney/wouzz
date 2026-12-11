// Où la lecture du prompteur s'est arrêtée : l'indice du mot et quelques mots autour, pour la retrouver
// après une retouche du texte. Une position abîmée se remet à zéro : elle ne coûte jamais le texte.

use serde::{Deserialize, Serialize};

/// Mots de contexte au plus.
pub const MAX_CONTEXT_WORDS: usize = 8;
/// Caractères au plus par mot de contexte.
pub const MAX_CONTEXT_WORD_CHARS: usize = 200;
/// Caractères au plus du titre de section.
pub const MAX_SECTION_TITLE_CHARS: usize = 500;
/// Un texte de 20 000 caractères ne compte pas plus de mots que de caractères.
pub const MAX_WORD_INDEX: u32 = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrompterProgress {
    pub word_index: u32,
    pub context_snippet: Vec<String>,
    pub context_offset: u32,
    pub section_title: String,
}

impl PrompterProgress {
    /// Dans les bornes : au plus 8 mots de 200 caractères, un titre de 500 caractères, un décalage dans
    /// le contexte.
    pub fn is_valid(&self) -> bool {
        self.word_index <= MAX_WORD_INDEX
            && self.context_snippet.len() <= MAX_CONTEXT_WORDS
            && self
                .context_snippet
                .iter()
                .all(|word| word.chars().count() <= MAX_CONTEXT_WORD_CHARS)
            && self.context_offset as usize <= self.context_snippet.len()
            && self.section_title.chars().count() <= MAX_SECTION_TITLE_CHARS
    }

    /// Lecture sans confiance d'une valeur du fichier : illisible ou hors bornes, la position repart de zéro.
    pub fn from_untrusted(value: Option<serde_json::Value>) -> Self {
        value
            .and_then(|value| serde_json::from_value::<Self>(value).ok())
            .filter(Self::is_valid)
            .unwrap_or_default()
    }
}
