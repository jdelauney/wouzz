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

/// Taille du texte, en pixels pour une vidéo de 1080 px de haut (mise à l'échelle des autres définitions).
pub const MIN_SIZE_PX: u16 = 24;
pub const MAX_SIZE_PX: u16 = 120;
/// Taille d'origine : un vingtième de 1080 px, l'ancienne taille « Moyenne ».
pub const DEFAULT_SIZE_PX: u16 = 54;

/// Les anciennes tailles nommées, relues en pixels (fichiers écrits avant la taille en px).
const LEGACY_SIZES: [(&str, u16); 4] = [
    ("small", 42),
    ("medium", 54),
    ("large", 68),
    ("extra_large", 83),
];

/// Ce que le fichier ou la page peut porter pour la taille : un nombre, ou un ancien nom.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredSize {
    Pixels(u64),
    Legacy(String),
}

/// Lit la taille : un nombre trop grand est gardé tel quel (saturé), pour que les bornes le refusent
/// avec un message clair plutôt qu'une erreur de lecture ; un nom inconnu est une erreur de lecture.
fn deserialize_size<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    match StoredSize::deserialize(deserializer)? {
        StoredSize::Pixels(pixels) => Ok(u16::try_from(pixels).unwrap_or(u16::MAX)),
        StoredSize::Legacy(name) => LEGACY_SIZES
            .iter()
            .find(|(legacy, _)| *legacy == name)
            .map(|(_, pixels)| *pixels)
            .ok_or_else(|| serde::de::Error::custom("taille inconnue")),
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

/// Le style complet. `Default` est le style d'origine : Segoe UI, 54 px, Blanc, fond Noir à 70 %.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionStyle {
    pub font: CaptionFont,
    /// Hauteur du texte en pixels, de `MIN_SIZE_PX` à `MAX_SIZE_PX`.
    #[serde(deserialize_with = "deserialize_size")]
    pub size: u16,
    pub text_color: PaletteColor,
    pub background: CaptionBackground,
    /// Opacité du fond en pour cent, de 0 à 100 par pas de 5.
    pub background_opacity: u8,
}

impl Default for CaptionStyle {
    fn default() -> Self {
        Self {
            font: CaptionFont::default(),
            size: DEFAULT_SIZE_PX,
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

    /// La taille et l'opacité sont dans leurs bornes (24 à 120 px ; 0 à 100 %, par pas de 5). Les
    /// autres champs sont des énumérations fermées : une valeur inconnue n'a pas pu être lue.
    pub fn is_within_bounds(&self) -> bool {
        (MIN_SIZE_PX..=MAX_SIZE_PX).contains(&self.size)
            && self.background_opacity <= MAX_OPACITY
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
