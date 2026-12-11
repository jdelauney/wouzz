// Ce que le prompteur garde : le texte du créateur, la vitesse de lecture et la taille du texte.
// Les bornes sont celles de la spec de US-036 ; le cœur les revérifie à chaque écriture et à chaque
// lecture, l'interface ne fait que les répéter.

use std::fmt;
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Longueur maximale du texte, en caractères Unicode (pas en octets).
pub const MAX_TEXT_CHARS: usize = 20_000;
pub const SPEED_RANGE_WPM: RangeInclusive<u16> = 60..=300;
pub const SPEED_STEP_WPM: u16 = 10;
pub const SPEED_ORIGIN_WPM: u16 = 140;
pub const TEXT_SIZE_RANGE: RangeInclusive<u16> = 24..=72;
pub const TEXT_SIZE_STEP: u16 = 4;
pub const TEXT_SIZE_ORIGIN: u16 = 40;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrompterDocument {
    #[serde(default)]
    pub text: String,
    pub speed_wpm: u16,
    pub text_size: u16,
}

/// Pourquoi un document est refusé. Le message est celui que voit le créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentError {
    TextTooLong,
    SpeedOutOfRange,
    TextSizeOutOfRange,
}

impl fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TextTooLong => "Le texte dépasse 20 000 caractères.",
            Self::SpeedOutOfRange => {
                "La vitesse doit être comprise entre 60 et 300 mots par minute."
            }
            Self::TextSizeOutOfRange => "La taille du texte doit être comprise entre 24 et 72.",
        })
    }
}

impl Default for PrompterDocument {
    fn default() -> Self {
        Self {
            text: String::new(),
            speed_wpm: SPEED_ORIGIN_WPM,
            text_size: TEXT_SIZE_ORIGIN,
        }
    }
}

fn is_on_step(value: u16, range: &RangeInclusive<u16>, step: u16) -> bool {
    range.contains(&value) && (value - range.start()).is_multiple_of(step)
}

impl PrompterDocument {
    pub fn validate(&self) -> Result<(), DocumentError> {
        if self.text.chars().count() > MAX_TEXT_CHARS {
            return Err(DocumentError::TextTooLong);
        }
        if !is_on_step(self.speed_wpm, &SPEED_RANGE_WPM, SPEED_STEP_WPM) {
            return Err(DocumentError::SpeedOutOfRange);
        }
        if !is_on_step(self.text_size, &TEXT_SIZE_RANGE, TEXT_SIZE_STEP) {
            return Err(DocumentError::TextSizeOutOfRange);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(text: &str, speed_wpm: u16, text_size: u16) -> PrompterDocument {
        PrompterDocument {
            text: text.to_string(),
            speed_wpm,
            text_size,
        }
    }

    #[test]
    fn default_document_is_valid_and_empty() {
        let origin = PrompterDocument::default();
        assert_eq!(origin.validate(), Ok(()));
        assert_eq!(
            (origin.text.as_str(), origin.speed_wpm, origin.text_size),
            ("", 140, 40)
        );
    }

    #[test]
    fn text_is_counted_in_characters_not_bytes() {
        let accents = "é".repeat(MAX_TEXT_CHARS);
        assert_eq!(document(&accents, 140, 40).validate(), Ok(()));
        let too_long = "é".repeat(MAX_TEXT_CHARS + 1);
        assert_eq!(
            document(&too_long, 140, 40).validate(),
            Err(DocumentError::TextTooLong)
        );
    }

    #[test]
    fn speed_and_size_keep_to_their_bounds_and_steps() {
        assert_eq!(document("", 60, 24).validate(), Ok(()));
        assert_eq!(document("", 300, 72).validate(), Ok(()));
        for speed in [50, 145, 310] {
            assert_eq!(
                document("", speed, 40).validate(),
                Err(DocumentError::SpeedOutOfRange)
            );
        }
        for size in [20, 42, 76] {
            assert_eq!(
                document("", 140, size).validate(),
                Err(DocumentError::TextSizeOutOfRange)
            );
        }
    }
}
