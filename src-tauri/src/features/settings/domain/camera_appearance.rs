// Les réglages des rubriques « Bulle caméra » et « Enregistrement » : la forme, la proportion du portrait et l'ombre de la bulle (une
// valeur bornée, comme les autres rubriques) et les limites du nom de la caméra et du chemin du
// dossier des vidéos. Ces deux derniers sont des textes : ils vivent dans `Settings` (comme le micro),
// pas dans `Appearance`, qui reste copiable et lue 60 fois par seconde par le calque.
// Pur calcul, sans Windows ni disque.

use serde::{Deserialize, Deserializer, Serialize};

use crate::features::camera::domain::bubble_shape::{BubbleShape, PortraitRatio};

/// Longueur la plus longue d'un nom de caméra, en caractères.
pub const CAMERA_NAME_MAX_CHARS: usize = 256;
/// Longueur la plus longue du chemin du dossier des vidéos, en caractères (`MAX_PATH`).
pub const VIDEO_FOLDER_MAX_CHARS: usize = 260;

/// Rubrique « Bulle caméra » (la forme et l'ombre ; la caméra, un nom, est gardée à part).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
}

/// Lit l'ombre sans confiance : tout ce qui n'est pas un vrai/faux (fichier modifié à la main) donne
/// « sans ombre », jamais une erreur qui ferait perdre le fichier.
fn bool_or_false<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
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
    /// La bulle du préréglage « Tutoriel » : ronde et sans ombre, comme avant les Réglages.
    pub const fn tutorial() -> Self {
        Self {
            shape: BubbleShape::Round,
            portrait_ratio: PortraitRatio::ThreeFourths,
            shadow: false,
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
    fn folder_paths_are_bounded() {
        assert!(is_valid_folder_text("D:\\Tutoriels"));
        assert!(is_valid_folder_text(&format!("D:\\{}", "a".repeat(257))));
        assert!(!is_valid_folder_text(&format!("D:\\{}", "a".repeat(258))));
        assert!(!is_valid_folder_text(""));
    }
}
