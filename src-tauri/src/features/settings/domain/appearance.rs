// Les réglages d'apparence des effets : une sous-structure par rubrique des Réglages, des bornes
// vérifiées par le cœur, et les valeurs du préréglage « Tutoriel ». La palette des pastilles est dans
// `palette`, et les réglages que la page peut changer (`Setting`) dans `setting` : ils sont ré-exportés
// ici, les chemins d'import ne changent pas. Pur calcul, sans Windows ni disque : se teste sans écran.
// Une rubrique de plus s'ajoute avec sa sous-structure, ses bornes, ses entrées dans `Setting` et
// `Section`, et une ligne dans `reset`.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::camera_appearance::CameraAppearance;
pub use super::effects_appearance::{ClicksAppearance, KeysAppearance, KeysPosition};
pub use super::palette::{PaletteColor, PaletteEntry, palette_entries};
pub use super::setting::{Setting, SettingRefused, SettingValue};
pub use super::tools_appearance::{AnnotationsAppearance, SpotlightAppearance, ZoomAppearance};

/// Taille de l'anneau (diamètre au milieu du trait), en pixels.
pub const RING_SIZE_RANGE: RangeInclusive<u16> = 24..=96;
/// Épaisseur du trait de l'anneau, en pixels.
pub const RING_THICKNESS_RANGE: RangeInclusive<u16> = 2..=10;
/// Opacité de l'anneau, en pour cent (en dessous, l'anneau se perd sur certains fonds).
pub const RING_OPACITY_RANGE: RangeInclusive<u16> = 30..=100;

/// Rubrique « Anneau ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RingAppearance {
    pub color: PaletteColor,
    /// Diamètre au milieu du trait, en pixels.
    pub size: u16,
    /// Épaisseur du trait, en pixels.
    pub thickness: u16,
    /// En pour cent.
    pub opacity: u16,
}

impl RingAppearance {
    /// L'anneau du préréglage « Tutoriel » : celui d'avant les Réglages (violet, 56 px, 4 px).
    pub const fn tutorial() -> Self {
        Self {
            color: PaletteColor::Violet,
            size: 56,
            thickness: 4,
            opacity: 100,
        }
    }

    fn clamped(self) -> Self {
        Self {
            size: clamp_to(self.size, &RING_SIZE_RANGE),
            thickness: clamp_to(self.thickness, &RING_THICKNESS_RANGE),
            opacity: clamp_to(self.opacity, &RING_OPACITY_RANGE),
            ..self
        }
    }
}

impl Default for RingAppearance {
    fn default() -> Self {
        Self::tutorial()
    }
}

/// Tous les réglages d'apparence. Un champ absent du fichier prend la valeur du « Tutoriel » : un
/// fichier écrit avant une rubrique reste lisible.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub ring: RingAppearance,
    pub clicks: ClicksAppearance,
    pub keys: KeysAppearance,
    pub spotlight: SpotlightAppearance,
    pub zoom: ZoomAppearance,
    pub annotations: AnnotationsAppearance,
    pub camera: CameraAppearance,
}

impl Appearance {
    /// Les valeurs du préréglage « Tutoriel » (voir `Preset::appearance`).
    pub const fn tutorial() -> Self {
        Self {
            ring: RingAppearance::tutorial(),
            clicks: ClicksAppearance::tutorial(),
            keys: KeysAppearance::tutorial(),
            spotlight: SpotlightAppearance::tutorial(),
            zoom: ZoomAppearance::tutorial(),
            annotations: AnnotationsAppearance::tutorial(),
            camera: CameraAppearance::tutorial(),
        }
    }

    /// Ramène chaque valeur dans ses bornes (utilisé pour reconnaître un fichier hors bornes).
    pub fn clamped(self) -> Self {
        Self {
            ring: self.ring.clamped(),
            clicks: self.clicks.clamped(),
            keys: self.keys.clamped(),
            spotlight: self.spotlight.clamped(),
            zoom: self.zoom.clamped(),
            annotations: self.annotations.clamped(),
            camera: self.camera,
        }
    }

    /// Chaque valeur est dans ses bornes. Faux : le fichier a été modifié à la main, il est refusé
    /// en entier (voir `Settings::into_valid`).
    pub fn is_within_bounds(&self) -> bool {
        self.clamped() == *self
    }

    /// Ramène une rubrique, et elle seule, aux valeurs du « Tutoriel ».
    pub fn reset(&mut self, section: Section) {
        self.reset_to(section, &Self::tutorial());
    }

    /// Ramène une rubrique, et elle seule, aux valeurs de `source` (le préréglage actif).
    pub fn reset_to(&mut self, section: Section, source: &Appearance) {
        match section {
            Section::Ring => self.ring = source.ring,
            Section::Clicks => self.clicks = source.clicks,
            Section::Keys => self.keys = source.keys,
            Section::Spotlight => self.spotlight = source.spotlight,
            Section::Zoom => self.zoom = source.zoom,
            Section::Annotations => self.annotations = source.annotations,
            Section::Camera => self.camera = source.camera,
            // Le dossier des vidéos est un texte gardé dans `Settings` : `SettingsService` le rétablit.
            Section::Recording => {}
        }
    }
}

/// Une rubrique des Réglages ; le nom est celui de la barre latérale de la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Ring,
    Clicks,
    Keys,
    Spotlight,
    Zoom,
    Annotations,
    Camera,
    Recording,
}

fn clamp_to(value: u16, range: &RangeInclusive<u16>) -> u16 {
    value.clamp(*range.start(), *range.end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_values_are_inside_their_bounds() {
        let tutorial = Appearance::tutorial();
        assert_eq!(tutorial.clamped(), tutorial);
    }

    #[test]
    fn file_values_out_of_bounds_are_recognised() {
        let wild: Appearance =
            serde_json::from_str(r#"{"ring":{"size":999,"thickness":0,"opacity":5}}"#).unwrap();
        assert!(!wild.is_within_bounds());
        let ring = wild.clamped().ring;
        assert_eq!((ring.size, ring.thickness, ring.opacity), (96, 2, 30));
        assert!(Appearance::tutorial().is_within_bounds());
    }
}
