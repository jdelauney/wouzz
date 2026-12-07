// Les réglages des rubriques « Effets de clic » et « Affichage des touches » : sous-structures,
// bornes et valeurs du préréglage « Tutoriel » (celles du rendu d'avant les Réglages). Pur calcul,
// sans Windows ni disque. Les bornes ne viennent pas des specs des effets (US-002, US-003 n'en
// fixent pas) : ce sont celles du plan d'US-016.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::appearance::PaletteColor;

/// Taille de l'onde de clic (diamètre à son plus grand), en pixels.
pub const CLICK_SIZE_RANGE: RangeInclusive<u16> = 40..=160;
/// Durée de vie de l'onde de clic, en millisecondes.
pub const CLICK_DURATION_RANGE: RangeInclusive<u16> = 200..=800;
/// Taille du texte du bandeau des touches, en pixels.
pub const KEYS_TEXT_SIZE_RANGE: RangeInclusive<u16> = 16..=48;
/// Durée d'affichage d'un raccourci, en millisecondes (1 à 4 secondes).
pub const KEYS_DURATION_RANGE: RangeInclusive<u16> = 1000..=4000;

/// Rubrique « Effets de clic ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClicksAppearance {
    pub left_color: PaletteColor,
    pub right_color: PaletteColor,
    /// Diamètre de l'onde à son plus grand, en pixels (écran à 100 % d'échelle).
    pub size: u16,
    /// En millisecondes.
    pub duration_ms: u16,
}

impl ClicksAppearance {
    /// Les ondes du préréglage « Tutoriel » : celles d'avant les Réglages (violette à gauche, ambre à
    /// droite, 76 px, 600 ms).
    pub const fn tutorial() -> Self {
        Self {
            left_color: PaletteColor::Violet,
            right_color: PaletteColor::Ambre,
            size: 76,
            duration_ms: 600,
        }
    }

    pub(super) fn clamped(self) -> Self {
        Self {
            size: clamp_to(self.size, &CLICK_SIZE_RANGE),
            duration_ms: clamp_to(self.duration_ms, &CLICK_DURATION_RANGE),
            ..self
        }
    }
}

impl Default for ClicksAppearance {
    fn default() -> Self {
        Self::tutorial()
    }
}

/// Où le bandeau des touches se pose sur l'écran : une liste fermée, quatre valeurs seulement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeysPosition {
    BottomCenter,
    BottomLeft,
    BottomRight,
    TopCenter,
}

impl KeysPosition {
    pub const ALL: [Self; 4] = [
        Self::BottomCenter,
        Self::BottomLeft,
        Self::BottomRight,
        Self::TopCenter,
    ];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::BottomCenter => "bottom_center",
            Self::BottomLeft => "bottom_left",
            Self::BottomRight => "bottom_right",
            Self::TopCenter => "top_center",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|position| position.id() == id)
    }
}

/// Rubrique « Affichage des touches ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeysAppearance {
    pub position: KeysPosition,
    /// Taille du texte, en pixels (écran à 100 % d'échelle).
    pub text_size: u16,
    /// Durée d'affichage d'un raccourci, en millisecondes.
    pub duration_ms: u16,
}

impl KeysAppearance {
    /// Le bandeau du préréglage « Tutoriel » : celui d'avant les Réglages (bas centre, 26 px, 2 s).
    pub const fn tutorial() -> Self {
        Self {
            position: KeysPosition::BottomCenter,
            text_size: 26,
            duration_ms: 2000,
        }
    }

    pub(super) fn clamped(self) -> Self {
        Self {
            text_size: clamp_to(self.text_size, &KEYS_TEXT_SIZE_RANGE),
            duration_ms: clamp_to(self.duration_ms, &KEYS_DURATION_RANGE),
            ..self
        }
    }
}

impl Default for KeysAppearance {
    fn default() -> Self {
        Self::tutorial()
    }
}

pub(super) fn clamp_to(value: u16, range: &RangeInclusive<u16>) -> u16 {
    value.clamp(*range.start(), *range.end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_ids_match_the_names_written_in_the_file() {
        for position in KeysPosition::ALL {
            let written = serde_json::to_string(&position).unwrap();
            assert_eq!(written, format!("\"{}\"", position.id()));
            assert_eq!(KeysPosition::from_id(position.id()), Some(position));
        }
        assert_eq!(KeysPosition::from_id("milieu"), None);
    }

    #[test]
    fn tutorial_values_are_inside_their_bounds() {
        assert_eq!(
            ClicksAppearance::tutorial().clamped(),
            ClicksAppearance::tutorial()
        );
        assert_eq!(
            KeysAppearance::tutorial().clamped(),
            KeysAppearance::tutorial()
        );
    }
}
