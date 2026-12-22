// Ce que le créateur règle dans un profil (définition, qualité de l'image, qualité du son), en valeurs
// d'une liste fermée, et la « recette » d'encodage qui en sort avec les réglages du profil de départ.

use serde::{Deserialize, Serialize};

use super::export_profile::{COPY_SOUND, ExportProfile, FrameLimit, HD_720, HD_1080};
use super::weight_limit::WeightLimit;

/// La jauge de l'image va de 0 (« plus léger », `crf 30`) à 7 (« plus net », `crf 16`).
pub const MAX_QUALITY: u8 = 7;
const LIGHTEST_CRF: u8 = 30;
const CRF_STEP: u8 = 2;

const LIGHT_SOUND: &[&str] = &["-c:a", "aac", "-b:a", "64k"];
/// Les réglages du son conseillés par YouTube.
const HIGH_SOUND: &[&str] = &["-c:a", "aac", "-b:a", "384k", "-ar", "48000"];

/// La définition à ne pas dépasser : l'image n'est jamais agrandie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Definition {
    #[serde(rename = "original")]
    Original,
    #[serde(rename = "1080p")]
    FullHd,
    #[serde(rename = "720p")]
    Hd,
}

impl Definition {
    pub fn of(limit: Option<FrameLimit>) -> Self {
        match limit {
            Some(HD_720) => Self::Hd,
            Some(_) => Self::FullHd,
            None => Self::Original,
        }
    }

    fn frame_limit(self) -> Option<FrameLimit> {
        match self {
            Self::Original => None,
            Self::FullHd => Some(HD_1080),
            Self::Hd => Some(HD_720),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SoundQuality {
    Light,
    /// Le son de la vidéo, recopié sans perte.
    Normal,
    High,
}

impl SoundQuality {
    fn arguments(self) -> &'static [&'static str] {
        match self {
            Self::Light => LIGHT_SOUND,
            Self::Normal => COPY_SOUND,
            Self::High => HIGH_SOUND,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSettings {
    pub definition: Definition,
    pub quality: u8,
    pub sound: SoundQuality,
    /// La limite de poids en Mo, qui remplace la qualité de l'image. Absente d'un fichier d'avant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_megabytes: Option<u32>,
}

impl ProfileSettings {
    pub fn is_within_bounds(&self) -> bool {
        let is_valid_limit = self
            .max_megabytes
            .is_none_or(|megabytes| WeightLimit::new(megabytes).is_some());
        self.quality <= MAX_QUALITY && is_valid_limit
    }

    /// Le cran de la jauge pour un `crf` ; entre deux crans, le plus net.
    pub fn quality_for_crf(crf: u8) -> u8 {
        (LIGHTEST_CRF.saturating_sub(crf).div_ceil(CRF_STEP)).min(MAX_QUALITY)
    }

    /// La recette de ces réglages, avec ceux que le profil de départ garde pour lui.
    pub fn recipe(self, base: ExportProfile, label: &str) -> ExportRecipe {
        ExportRecipe {
            label: label.to_string(),
            frame_limit: self.definition.frame_limit(),
            crf: LIGHTEST_CRF - CRF_STEP * self.quality.min(MAX_QUALITY),
            encoder_arguments: base.encoder_arguments,
            audio_arguments: self.sound.arguments(),
            limit: self.max_megabytes.and_then(WeightLimit::new),
        }
    }

    /// Ce que ces réglages font à la vidéo, en mots simples.
    pub fn describe(&self) -> String {
        let definition = match self.definition {
            Definition::Original => "Même définition",
            Definition::FullHd => "1080p au plus",
            Definition::Hd => "720p au plus",
        };
        let sound = match self.sound {
            SoundQuality::Light => "léger",
            SoundQuality::Normal => "normal",
            SoundQuality::High => "élevé",
        };
        let (step, steps) = (self.quality + 1, MAX_QUALITY + 1);
        let image = self.max_megabytes.map_or_else(
            || format!("image {step} sur {steps}"),
            |megabytes| format!("{megabytes} Mo au plus"),
        );
        format!("{definition}, {image}, son {sound}.")
    }
}

/// Tout ce qu'il faut pour encoder : le nom repris dans le fichier exporté et les réglages `ffmpeg`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportRecipe {
    pub label: String,
    /// `None` : la définition de la vidéo est gardée.
    pub frame_limit: Option<FrameLimit>,
    pub crf: u8,
    pub encoder_arguments: &'static [&'static str],
    pub audio_arguments: &'static [&'static str],
    /// La limite de poids : elle remplace `crf` par un débit, en deux passes.
    pub limit: Option<WeightLimit>,
}

impl ExportRecipe {
    /// Le débit demandé pour le son ; `None` quand celui de la source est recopié.
    pub fn sound_bits_per_second(&self) -> Option<u64> {
        let mut arguments = self.audio_arguments.iter();
        arguments.find(|argument| **argument == "-b:a")?;
        let kilobits = arguments.next()?.strip_suffix('k')?.parse::<u64>().ok()?;
        Some(kilobits * 1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untouched_values_of_youtube_give_the_provided_recipe() {
        let settings = ExportProfile::YOUTUBE.default_settings();
        assert_eq!(
            settings.recipe(ExportProfile::YOUTUBE, "YouTube"),
            ExportProfile::YOUTUBE.recipe()
        );
    }

    #[test]
    fn the_gauge_goes_from_crf_30_to_crf_16() {
        let crf = |quality| {
            ProfileSettings {
                quality,
                ..ExportProfile::LIGHT.default_settings()
            }
            .recipe(ExportProfile::LIGHT, "x")
            .crf
        };
        assert_eq!((crf(0), crf(MAX_QUALITY)), (30, 16));
        let gauges: Vec<u8> = ExportProfile::ALL
            .iter()
            .map(|profile| profile.default_settings().quality)
            .collect();
        assert_eq!(gauges, [6, 1, 7, 3, 5, 6]);
    }

    #[test]
    fn only_an_encoded_sound_has_a_known_rate() {
        let rate = |sound| {
            ProfileSettings {
                sound,
                ..ExportProfile::LIGHT.default_settings()
            }
            .recipe(ExportProfile::LIGHT, "x")
            .sound_bits_per_second()
        };
        assert_eq!(rate(SoundQuality::Light), Some(64_000));
        assert_eq!(rate(SoundQuality::Normal), None);
        assert_eq!(rate(SoundQuality::High), Some(384_000));
    }
}
