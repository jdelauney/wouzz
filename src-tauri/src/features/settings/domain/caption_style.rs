// Le style des sous-titres incrustés (US-034) : police, taille, couleur du texte, couleur et opacité
// du fond. Il est gardé à part des réglages d'apparence (hors préréglages) et lu avec tolérance : un
// style abîmé dans `settings.json` redonne le style d'origine, sans jamais faire refuser le reste.
// Pur calcul, sans Windows ni disque.

use serde::{Deserialize, Deserializer, Serialize};

use super::palette::PaletteColor;

/// Identifiant du fond « Noir » dans le fichier (les autres fonds portent le nom d'une pastille).
const BLACK_ID: &str = "noir";
/// Opacité du fond : de 0 à 100 %, par pas de 5.
const MAX_OPACITY: u8 = 100;
const OPACITY_STEP: u8 = 5;

/// Les polices proposées : toutes présentes sur Windows 11, pour que la vidéo ressemble à l'aperçu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptionFont {
    #[default]
    #[serde(rename = "Segoe UI")]
    SegoeUi,
    Arial,
    Calibri,
    Verdana,
    Georgia,
    Consolas,
}

impl CaptionFont {
    /// Le nom de la police pour Windows (identique à celui écrit dans le fichier).
    pub fn face_name(self) -> &'static str {
        match self {
            Self::SegoeUi => "Segoe UI",
            Self::Arial => "Arial",
            Self::Calibri => "Calibri",
            Self::Verdana => "Verdana",
            Self::Georgia => "Georgia",
            Self::Consolas => "Consolas",
        }
    }
}

/// Les quatre tailles nommées : la hauteur du texte est celle de l'image divisée par `height_divisor`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl CaptionSize {
    /// Diviseur de la hauteur de l'image : 1080 px donnent 41, 54, 67 ou 83 px de texte.
    pub fn height_divisor(self) -> u32 {
        match self {
            Self::Small => 26,
            Self::Medium => 20,
            Self::Large => 16,
            Self::ExtraLarge => 13,
        }
    }
}

/// La couleur du fond : le noir d'origine (absent de la palette) ou une pastille.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptionBackground {
    #[default]
    Black,
    Color(PaletteColor),
}

impl CaptionBackground {
    /// Rouge, vert, bleu. Le noir est le gris 16 de l'incrustation d'origine (US-013).
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Black => [16, 16, 16],
            Self::Color(color) => color.rgb(),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Black => BLACK_ID,
            Self::Color(color) => color.id(),
        }
    }
}

impl Serialize for CaptionBackground {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for CaptionBackground {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        if id == BLACK_ID {
            return Ok(Self::Black);
        }
        PaletteColor::from_id(&id)
            .map(Self::Color)
            .ok_or_else(|| serde::de::Error::custom("fond inconnu"))
    }
}

/// Le style complet. `Default` est le style d'origine : Segoe UI, Moyenne, Blanc, fond Noir à 70 %.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionStyle {
    pub font: CaptionFont,
    pub size: CaptionSize,
    pub text_color: PaletteColor,
    pub background: CaptionBackground,
    /// Opacité du fond en pour cent, de 0 à 100 par pas de 5.
    pub background_opacity: u8,
}

impl Default for CaptionStyle {
    fn default() -> Self {
        Self {
            font: CaptionFont::default(),
            size: CaptionSize::default(),
            text_color: PaletteColor::Blanc,
            background: CaptionBackground::default(),
            background_opacity: 70,
        }
    }
}

impl CaptionStyle {
    /// Vrai pour le style d'origine : il n'est alors pas écrit dans le fichier.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// L'opacité du fond sur 0 à 255 (0 transparent, 255 plein), arrondie au plus proche. Au-delà de
    /// 100 %, le fond reste plein : jamais de débordement.
    pub fn background_alpha(&self) -> u8 {
        let percent = u32::from(self.background_opacity.min(MAX_OPACITY));
        ((percent * u32::from(u8::MAX) + 50) / 100) as u8
    }

    /// L'opacité est dans ses bornes (0 à 100, par pas de 5). Les autres champs sont des énumérations
    /// fermées : une valeur inconnue n'a pas pu être lue.
    pub fn is_within_bounds(&self) -> bool {
        self.background_opacity <= MAX_OPACITY
            && self.background_opacity.is_multiple_of(OPACITY_STEP)
    }

    /// Lecture sans confiance d'une valeur du fichier : un style illisible ou hors bornes, quel que
    /// soit le défaut, redonne le style d'origine.
    pub fn from_untrusted(value: serde_json::Value) -> Self {
        serde_json::from_value::<Self>(value)
            .ok()
            .filter(Self::is_within_bounds)
            .unwrap_or_default()
    }
}

/// Lecture tolérante du champ `caption_style` de `Settings` : jamais d'erreur, donc jamais un fichier
/// refusé à cause du seul style.
pub fn deserialize_tolerant<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<CaptionStyle, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(CaptionStyle::from_untrusted(value))
}
