// Les réglages des rubriques « Projecteur », « Zoom » et « Annotations » : sous-structures, bornes et
// valeurs du préréglage « Tutoriel » (celles du rendu d'avant les Réglages). Pur calcul, sans Windows
// ni disque. Les specs US-008, US-009 et US-010 ne fixent que les valeurs d'origine : les bornes sont
// celles du plan d'US-016 (le zoom garde la grille de US-009, 1,5 à 4 par pas de 0,5).

use std::ops::RangeInclusive;
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize};

use super::appearance::PaletteColor;
use super::effects_appearance::clamp_to;
use crate::features::overlay::domain::annotation_shape::AnnotationShape;

/// Rayon du cercle clair du projecteur, en pixels.
pub const SPOTLIGHT_RADIUS_RANGE: RangeInclusive<u16> = 100..=400;
/// Assombrissement du projecteur, en pour cent (en dessous, l'effet ne se voit plus ; au-dessus, le
/// bureau n'est plus lisible).
pub const SPOTLIGHT_DARKNESS_RANGE: RangeInclusive<u16> = 30..=90;
/// Grossissement de départ du zoom, en dixièmes (1,5 à 4). `f32` empêcherait `Eq` sur les réglages.
pub const ZOOM_START_RANGE: RangeInclusive<u16> = 15..=40;
/// Pas du grossissement, en dixièmes : celui du zoom en direct (un demi).
pub const ZOOM_START_STEP: u16 = 5;
/// Épaisseur du trait des annotations, en pixels.
pub const ANNOTATION_THICKNESS_RANGE: RangeInclusive<u16> = 2..=12;
/// Délai avant l'effacement automatique des traits, en secondes (0 = « Jamais », hors de cette plage).
pub const ANNOTATION_CLEAR_AFTER_RANGE: RangeInclusive<u16> = 2..=10;
/// « Jamais » : les traits restent jusqu'à Échap.
pub const CLEAR_AFTER_NEVER: u16 = 0;

/// Rubrique « Projecteur ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpotlightAppearance {
    /// Rayon du cercle clair, en pixels (écran à 100 % d'échelle).
    pub radius: u16,
    /// Part de noir posée sur l'écran assombri, en pour cent.
    pub darkness: u16,
}

impl SpotlightAppearance {
    /// Le projecteur du préréglage « Tutoriel » : celui d'avant les Réglages (160 px, 60 %).
    pub const fn tutorial() -> Self {
        Self {
            radius: 160,
            darkness: 60,
        }
    }

    pub(super) fn clamped(self) -> Self {
        Self {
            radius: clamp_to(self.radius, &SPOTLIGHT_RADIUS_RANGE),
            darkness: clamp_to(self.darkness, &SPOTLIGHT_DARKNESS_RANGE),
        }
    }
}

impl Default for SpotlightAppearance {
    fn default() -> Self {
        Self::tutorial()
    }
}

/// Rubrique « Zoom ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ZoomAppearance {
    /// Grossissement du prochain zoom, en dixièmes (20 pour 2×), par pas d'un demi.
    pub start_tenths: u16,
}

impl ZoomAppearance {
    /// Le zoom du préréglage « Tutoriel » : 2×, comme avant les Réglages.
    pub const fn tutorial() -> Self {
        Self { start_tenths: 20 }
    }

    /// Le grossissement de départ, tel que le zoom en direct l'attend.
    pub fn start_level(self) -> f32 {
        f32::from(self.start_tenths) / 10.0
    }

    pub(super) fn clamped(self) -> Self {
        Self {
            start_tenths: snap_zoom_start(self.start_tenths),
        }
    }
}

impl Default for ZoomAppearance {
    fn default() -> Self {
        Self::tutorial()
    }
}

/// Ramène un grossissement (en dixièmes) dans ses bornes et sur la grille du zoom : le zoom arrondit
/// au demi, la page doit montrer ce que le zoom fera.
pub fn snap_zoom_start(tenths: u16) -> u16 {
    let bounded = clamp_to(tenths, &ZOOM_START_RANGE);
    let snapped = (bounded + ZOOM_START_STEP / 2) / ZOOM_START_STEP * ZOOM_START_STEP;
    clamp_to(snapped, &ZOOM_START_RANGE)
}

/// Rubrique « Annotations ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnnotationsAppearance {
    pub color: PaletteColor,
    /// Épaisseur du trait, en pixels (écran à 100 % d'échelle).
    pub thickness: u16,
    /// La forme du prochain trait. Une valeur inconnue du fichier donne la forme libre, sans refuser
    /// le reste des réglages.
    #[serde(deserialize_with = "shape_or_free")]
    pub shape: AnnotationShape,
    /// Secondes avant l'effacement d'un trait terminé : 0 = « Jamais », sinon 2 à 10.
    #[serde(deserialize_with = "clear_after_or_never")]
    pub clear_after_secs: u16,
}

/// Lit la forme sans confiance : un nom inconnu (fichier modifié à la main, ou écrit par une version
/// plus récente) ou d'un autre genre donne « libre », jamais une erreur qui ferait perdre le fichier.
fn shape_or_free<'de, D: Deserializer<'de>>(deserializer: D) -> Result<AnnotationShape, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Lit le délai sans confiance : un nombre hors bornes est ramené à la plus proche, tout le reste
/// (texte, absent) donne « Jamais », sans faire perdre le fichier.
fn clear_after_or_never<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_i64().map_or(CLEAR_AFTER_NEVER, snap_clear_after))
}

/// Ramène un délai reçu à « Jamais » (0 ou moins) ou à la plage de 2 à 10 secondes.
pub fn snap_clear_after(seconds: i64) -> u16 {
    if seconds <= 0 {
        return CLEAR_AFTER_NEVER;
    }
    let bounded = seconds.clamp(
        i64::from(*ANNOTATION_CLEAR_AFTER_RANGE.start()),
        i64::from(*ANNOTATION_CLEAR_AFTER_RANGE.end()),
    );
    u16::try_from(bounded).unwrap_or(CLEAR_AFTER_NEVER)
}

impl AnnotationsAppearance {
    /// Le trait du préréglage « Tutoriel » : celui d'avant les Réglages (rouge corail, 4 px).
    pub const fn tutorial() -> Self {
        Self {
            color: PaletteColor::Rouge,
            thickness: 4,
            shape: AnnotationShape::Free,
            clear_after_secs: CLEAR_AFTER_NEVER,
        }
    }

    /// Le délai d'effacement automatique, ou `None` pour « Jamais ».
    pub fn clear_after(&self) -> Option<Duration> {
        (self.clear_after_secs != CLEAR_AFTER_NEVER)
            .then(|| Duration::from_secs(u64::from(self.clear_after_secs)))
    }

    pub(super) fn clamped(self) -> Self {
        Self {
            thickness: clamp_to(self.thickness, &ANNOTATION_THICKNESS_RANGE),
            clear_after_secs: snap_clear_after(i64::from(self.clear_after_secs)),
            ..self
        }
    }
}

impl Default for AnnotationsAppearance {
    fn default() -> Self {
        Self::tutorial()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_values_are_inside_their_bounds() {
        assert_eq!(
            SpotlightAppearance::tutorial().clamped(),
            SpotlightAppearance::tutorial()
        );
        assert_eq!(
            ZoomAppearance::tutorial().clamped(),
            ZoomAppearance::tutorial()
        );
        assert_eq!(
            AnnotationsAppearance::tutorial().clamped(),
            AnnotationsAppearance::tutorial()
        );
    }

    #[test]
    fn zoom_start_is_bounded_and_stepped() {
        assert_eq!(snap_zoom_start(0), 15);
        assert_eq!(snap_zoom_start(17), 15);
        assert_eq!(snap_zoom_start(18), 20);
        assert_eq!(snap_zoom_start(25), 25);
        assert_eq!(snap_zoom_start(999), 40);
    }

    #[test]
    fn zoom_start_level_is_in_times() {
        assert_eq!(ZoomAppearance { start_tenths: 25 }.start_level(), 2.5);
    }
}
