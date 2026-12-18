// Les réglages des rubriques « Bulle caméra » et « Enregistrement » : la forme, la proportion du portrait, l'ombre et le contour de la bulle
// (une valeur bornée, comme les autres rubriques) et les limites du nom de la caméra et du chemin du
// dossier des vidéos. Ces deux derniers sont des textes : ils vivent dans `Settings` (comme le micro),
// pas dans `Appearance`, qui reste copiable et lue 60 fois par seconde par le calque.
// Pur calcul, sans Windows ni disque.

use std::ops::RangeInclusive;

use serde::{Deserialize, Deserializer, Serialize};

use super::border_color::BorderColor;
use crate::features::camera::domain::bubble_shape::{
    BubbleShape, DEFAULT_CORNER_PERCENT, PortraitRatio,
};

/// Longueur la plus longue d'un nom de caméra, en caractères.
pub const CAMERA_NAME_MAX_CHARS: usize = 256;
/// Longueur la plus longue du chemin du dossier des vidéos, en caractères (`MAX_PATH`).
pub const VIDEO_FOLDER_MAX_CHARS: usize = 260;
/// Épaisseur du contour de la bulle, en pixels : de 0 (« Aucun ») à 12.
pub const BORDER_WIDTH_RANGE: RangeInclusive<u16> = 0..=12;
/// Arrondi des coins de la bulle, en pour cent : de 0 (coins droits) à 100 (côtés courts en demi-cercle).
pub const CORNER_PERCENT_RANGE: RangeInclusive<u16> = 0..=100;
/// Épaisseur du contour avant les Réglages : le liseré d'origine.
const DEFAULT_BORDER_WIDTH: u16 = 3;

/// Rubrique « Bulle caméra » (la forme, l'ombre et le contour ; la caméra, un nom, est gardée à part).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraAppearance {
    /// La forme de la bulle. Une valeur inconnue du fichier donne la bulle ronde, sans refuser le reste
    /// des réglages.
    #[serde(deserialize_with = "shape_or_round")]
    pub shape: BubbleShape,
    /// La proportion du portrait, gardée même quand une autre forme est choisie. Une valeur inconnue du
    /// fichier donne 3:4.
    #[serde(deserialize_with = "ratio_or_default")]
    pub portrait_ratio: PortraitRatio,
    /// L'ombre portée autour de la bulle. Une valeur du fichier qui n'est pas vrai/faux donne « sans ombre ».
    #[serde(deserialize_with = "bool_or_false")]
    pub shadow: bool,
    /// L'épaisseur du contour, en pixels, pris à l'intérieur de la bulle. Un fichier hors bornes est
    /// ramené à la borne ; une valeur qui n'est pas un nombre donne 3 px.
    #[serde(deserialize_with = "border_width_or_default")]
    pub border_width: u16,
    /// La couleur du contour. Un nom inconnu du fichier donne Graphite.
    #[serde(deserialize_with = "border_color_or_graphite")]
    pub border_color: BorderColor,
    /// L'arrondi des coins du carré, du rectangle et du portrait, en pour cent. Un fichier hors bornes
    /// est ramené à la borne ; une valeur qui n'est pas un nombre donne 44 %.
    #[serde(deserialize_with = "corner_percent_or_default")]
    pub corner_percent: u16,
    /// « Coller au bord » : un raccourci de coin pose la bulle contre les bords, sans marge. Une valeur du
    /// fichier qui n'est pas vrai/faux (ou absente) donne « décoché ».
    #[serde(deserialize_with = "bool_or_false")]
    pub stick_to_edge: bool,
}

impl Default for CameraAppearance {
    /// Un champ absent du fichier prend la valeur du « Tutoriel » : un fichier écrit avant le contour
    /// garde le liseré de 3 px graphite.
    fn default() -> Self {
        Self::tutorial()
    }
}

/// Lit l'ombre sans confiance : tout ce qui n'est pas un vrai/faux (fichier modifié à la main) donne
/// « sans ombre », jamais une erreur qui ferait perdre le fichier.
fn bool_or_false<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
}

/// Lit une valeur bornée sans confiance : un nombre hors bornes est ramené à la borne, tout autre genre
/// de valeur donne `default`, jamais une erreur qui ferait perdre le fichier.
fn bounded_or(value: &serde_json::Value, range: &RangeInclusive<u16>, default: u16) -> u16 {
    let Some(number) = value.as_i64() else {
        return default;
    };
    let bounded = number.clamp(i64::from(*range.start()), i64::from(*range.end()));
    u16::try_from(bounded).unwrap_or(default)
}

/// Lit l'épaisseur sans confiance : hors bornes, la borne ; pas un nombre, 3 px.
fn border_width_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(bounded_or(
        &value,
        &BORDER_WIDTH_RANGE,
        DEFAULT_BORDER_WIDTH,
    ))
}

/// Lit l'arrondi sans confiance : hors bornes, la borne ; pas un nombre, 44 %.
fn corner_percent_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(bounded_or(
        &value,
        &CORNER_PERCENT_RANGE,
        DEFAULT_CORNER_PERCENT,
    ))
}

/// Lit la couleur du contour sans confiance : un nom inconnu ou d'un autre genre donne Graphite.
fn border_color_or_graphite<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BorderColor, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_str()
        .and_then(BorderColor::from_id)
        .unwrap_or_default())
}

/// Lit la forme sans confiance : un nom inconnu (fichier modifié à la main, ou écrit par une version
/// plus récente) ou d'un autre genre donne « rond », jamais une erreur qui ferait perdre le fichier.
fn shape_or_round<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BubbleShape, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Lit la proportion sans confiance : un nom inconnu ou d'un autre genre donne 3:4, jamais une erreur.
fn ratio_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PortraitRatio, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

impl CameraAppearance {
    /// La bulle du préréglage « Tutoriel » : ronde, sans ombre, liseré graphite de 3 px, comme avant les Réglages.
    pub const fn tutorial() -> Self {
        Self {
            shape: BubbleShape::Round,
            portrait_ratio: PortraitRatio::ThreeFourths,
            shadow: false,
            border_width: DEFAULT_BORDER_WIDTH,
            border_color: BorderColor::Graphite,
            corner_percent: DEFAULT_CORNER_PERCENT,
            stick_to_edge: false,
        }
    }

    /// La forme à dessiner : le portrait prend ici sa proportion.
    pub fn bubble_shape(self) -> BubbleShape {
        self.shape.with_portrait_ratio(self.portrait_ratio)
    }
}

/// Un nom de caméra utilisable : non vide, 256 caractères au plus, sans caractère de contrôle.
pub fn is_valid_camera_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= CAMERA_NAME_MAX_CHARS
        && !name.chars().any(char::is_control)
}

/// Un chemin de dossier utilisable : non vide, 260 caractères au plus, sans caractère de contrôle.
/// Ce n'est qu'une borne de forme : que le dossier existe et soit inscriptible se vérifie sur le disque.
pub fn is_valid_folder_text(path: &str) -> bool {
    !path.trim().is_empty()
        && path.chars().count() <= VIDEO_FOLDER_MAX_CHARS
        && !path.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::settings::domain::palette::PaletteColor;

    #[test]
    fn camera_names_are_bounded() {
        assert!(is_valid_camera_name("Caméra USB Lumo"));
        assert!(is_valid_camera_name(&"é".repeat(256)));
        assert!(!is_valid_camera_name(&"é".repeat(257)));
        assert!(!is_valid_camera_name("  "));
        assert!(!is_valid_camera_name("Lumo\n"));
    }

    #[test]
    fn an_old_camera_section_without_ratio_reads_as_three_fourths() {
        let old: CameraAppearance =
            serde_json::from_str(r#"{"shape":"rectangle","shadow":true}"#).unwrap();
        assert_eq!(old.portrait_ratio, PortraitRatio::ThreeFourths);
        assert_eq!((old.shape, old.shadow), (BubbleShape::Rectangle, true));
        let unknown: CameraAppearance =
            serde_json::from_str(r#"{"shape":"portrait","portrait_ratio":"2_1"}"#).unwrap();
        assert_eq!(unknown.bubble_shape().width_for(400), 300);
        let wide: CameraAppearance =
            serde_json::from_str(r#"{"shape":"portrait","portrait_ratio":"9_16"}"#).unwrap();
        assert_eq!(wide.bubble_shape().width_for(400), 225);
    }

    #[test]
    fn an_old_camera_section_without_border_reads_as_three_pixels_graphite() {
        let old: CameraAppearance =
            serde_json::from_str(r#"{"shape":"rectangle","shadow":true}"#).unwrap();
        assert_eq!(
            (old.border_width, old.border_color),
            (3, BorderColor::Graphite)
        );
        let empty: CameraAppearance = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, CameraAppearance::tutorial());
    }

    #[test]
    fn a_border_from_the_file_is_bounded_and_an_unknown_color_is_graphite() {
        let wide: CameraAppearance =
            serde_json::from_str(r#"{"border_width":99,"border_color":"blanc"}"#).unwrap();
        assert_eq!(wide.border_width, 12);
        assert_eq!(wide.border_color, BorderColor::Palette(PaletteColor::Blanc));
        let negative: CameraAppearance =
            serde_json::from_str(r#"{"border_width":-4,"border_color":"kaki"}"#).unwrap();
        assert_eq!(
            (negative.border_width, negative.border_color),
            (0, BorderColor::Graphite)
        );
        let odd: CameraAppearance =
            serde_json::from_str(r#"{"border_width":"large","border_color":7}"#).unwrap();
        assert_eq!(
            (odd.border_width, odd.border_color),
            (3, BorderColor::Graphite)
        );
    }

    #[test]
    fn the_corner_percent_from_the_file_is_bounded_and_defaults_to_forty_four() {
        let old: CameraAppearance = serde_json::from_str(r#"{"shape":"rectangle"}"#).unwrap();
        assert_eq!(old.corner_percent, 44);
        let read = |text: &str| -> u16 {
            serde_json::from_str::<CameraAppearance>(text)
                .unwrap()
                .corner_percent
        };
        assert_eq!(read(r#"{"corner_percent":-5}"#), 0);
        assert_eq!(read(r#"{"corner_percent":150}"#), 100);
        assert_eq!(read(r#"{"corner_percent":70}"#), 70);
        assert_eq!(read(r#"{"corner_percent":"rond"}"#), 44);
    }

    // US-038 – « Wouzz relancé » : un fichier sans le champ, ou avec une valeur qui n'est pas vrai/faux, donne décoché
    #[test]
    fn stick_to_edge_reads_as_unchecked_unless_the_file_says_true() {
        let read = |text: &str| -> bool {
            serde_json::from_str::<CameraAppearance>(text)
                .unwrap()
                .stick_to_edge
        };
        assert!(!read(r#"{"shape":"rectangle"}"#));
        assert!(!read(r#"{"stick_to_edge":"oui"}"#));
        assert!(!read(r#"{"stick_to_edge":1}"#));
        assert!(read(r#"{"stick_to_edge":true}"#));
        assert!(!CameraAppearance::tutorial().stick_to_edge);
    }

    #[test]
    fn folder_paths_are_bounded() {
        assert!(is_valid_folder_text("D:\\Tutoriels"));
        assert!(is_valid_folder_text(&format!("D:\\{}", "a".repeat(257))));
        assert!(!is_valid_folder_text(&format!("D:\\{}", "a".repeat(258))));
        assert!(!is_valid_folder_text(""));
    }
}
