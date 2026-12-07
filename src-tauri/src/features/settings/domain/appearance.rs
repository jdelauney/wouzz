// Les réglages d'apparence des effets : une sous-structure par rubrique des Réglages, des bornes
// vérifiées par le cœur, une palette fixe de pastilles et les valeurs du préréglage « Tutoriel ».
// Pur calcul, sans Windows ni disque : se teste sans écran. Une rubrique de plus s'ajoute avec sa
// sous-structure, ses bornes, ses entrées dans `Setting` et `Section`, et une ligne dans `reset`.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::features::camera::domain::bubble_shape::BubbleShape;

use super::camera_appearance::CameraAppearance;
use super::effects_appearance::{
    CLICK_DURATION_RANGE, CLICK_SIZE_RANGE, KEYS_DURATION_RANGE, KEYS_TEXT_SIZE_RANGE,
};
pub use super::effects_appearance::{ClicksAppearance, KeysAppearance, KeysPosition};
use super::tools_appearance::{
    ANNOTATION_THICKNESS_RANGE, SPOTLIGHT_DARKNESS_RANGE, SPOTLIGHT_RADIUS_RANGE, ZOOM_START_RANGE,
    snap_zoom_start,
};
pub use super::tools_appearance::{AnnotationsAppearance, SpotlightAppearance, ZoomAppearance};

/// Taille de l'anneau (diamètre au milieu du trait), en pixels.
pub const RING_SIZE_RANGE: RangeInclusive<u16> = 24..=96;
/// Épaisseur du trait de l'anneau, en pixels.
pub const RING_THICKNESS_RANGE: RangeInclusive<u16> = 2..=10;
/// Opacité de l'anneau, en pour cent (en dessous, l'anneau se perd sur certains fonds).
pub const RING_OPACITY_RANGE: RangeInclusive<u16> = 30..=100;

/// Une des couleurs de la palette fixe : chacune reste lisible sur fond clair comme sombre grâce au
/// liseré sombre de l'anneau. Le nom écrit dans `settings.json` est celui de `id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaletteColor {
    Violet,
    Indigo,
    Bleu,
    Cyan,
    Vert,
    Jaune,
    Ambre,
    Orange,
    Rouge,
    Rose,
    Blanc,
}

impl PaletteColor {
    /// Les pastilles, dans l'ordre où la page les montre.
    pub const ALL: [Self; 11] = [
        Self::Violet,
        Self::Indigo,
        Self::Bleu,
        Self::Cyan,
        Self::Vert,
        Self::Jaune,
        Self::Ambre,
        Self::Orange,
        Self::Rouge,
        Self::Rose,
        Self::Blanc,
    ];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::Indigo => "indigo",
            Self::Bleu => "bleu",
            Self::Cyan => "cyan",
            Self::Vert => "vert",
            Self::Jaune => "jaune",
            Self::Ambre => "ambre",
            Self::Orange => "orange",
            Self::Rouge => "rouge",
            Self::Rose => "rose",
            Self::Blanc => "blanc",
        }
    }

    /// Le nom montré à la personne (nom accessible de la pastille).
    pub fn label(self) -> &'static str {
        match self {
            Self::Violet => "Violet",
            Self::Indigo => "Indigo",
            Self::Bleu => "Bleu",
            Self::Cyan => "Cyan",
            Self::Vert => "Vert",
            Self::Jaune => "Jaune",
            Self::Ambre => "Ambre",
            Self::Orange => "Orange",
            Self::Rouge => "Rouge",
            Self::Rose => "Rose",
            Self::Blanc => "Blanc",
        }
    }

    /// Rouge, vert, bleu. Le violet est `--violet-500` de `docs/design.md`, couleur d'origine de l'anneau.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Violet => [0xb8, 0x5d, 0xf1],
            Self::Indigo => [0x63, 0x66, 0xf1],
            Self::Bleu => [0x3b, 0x82, 0xf6],
            Self::Cyan => [0x22, 0xd3, 0xee],
            Self::Vert => [0x3e, 0xab, 0x5e],
            Self::Jaune => [0xfa, 0xcc, 0x15],
            // `--ambre-500` de `docs/design.md` : la couleur d'origine de l'onde du clic droit.
            Self::Ambre => [0xe8, 0xa1, 0x27],
            Self::Orange => [0xf9, 0x73, 0x16],
            Self::Rouge => [0xe9, 0x50, 0x4d],
            Self::Rose => [0xec, 0x48, 0x99],
            Self::Blanc => [0xf5, 0xf5, 0xf8],
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|color| color.id() == id)
    }
}

/// Une pastille telle que la page la reçoit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaletteEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub hex: String,
}

/// La palette fixe, envoyée à la page : le cœur reste la seule source des couleurs.
pub fn palette_entries() -> Vec<PaletteEntry> {
    PaletteColor::ALL
        .into_iter()
        .map(|color| {
            let [red, green, blue] = color.rgb();
            PaletteEntry {
                id: color.id(),
                label: color.label(),
                hex: format!("#{red:02x}{green:02x}{blue:02x}"),
            }
        })
        .collect()
}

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
        match section {
            Section::Ring => self.ring = RingAppearance::tutorial(),
            Section::Clicks => self.clicks = ClicksAppearance::tutorial(),
            Section::Keys => self.keys = KeysAppearance::tutorial(),
            Section::Spotlight => self.spotlight = SpotlightAppearance::tutorial(),
            Section::Zoom => self.zoom = ZoomAppearance::tutorial(),
            Section::Annotations => self.annotations = AnnotationsAppearance::tutorial(),
            Section::Camera => self.camera = CameraAppearance::tutorial(),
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

/// Les réglages que la page peut changer : une liste fermée, rien d'autre ne s'écrit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    RingColor,
    RingSize,
    RingThickness,
    RingOpacity,
    ClicksLeftColor,
    ClicksRightColor,
    ClicksSize,
    ClicksDuration,
    KeysPosition,
    KeysTextSize,
    KeysDuration,
    SpotlightRadius,
    SpotlightDarkness,
    ZoomStart,
    AnnotationsColor,
    AnnotationsThickness,
    CameraShape,
}

/// La valeur reçue de la page : un nombre (curseur) ou le nom d'une pastille.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Number(i64),
    Choice(String),
}

/// Pourquoi un réglage est refusé : valeur d'un autre genre que celui du réglage, ou pastille inconnue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingRefused;

impl std::fmt::Display for SettingRefused {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Ce réglage n'accepte pas cette valeur.")
    }
}

impl Setting {
    /// Applique la valeur reçue, bornée : un nombre trop grand ou trop petit est ramené à la borne.
    pub fn apply(
        self,
        appearance: &mut Appearance,
        value: &SettingValue,
    ) -> Result<(), SettingRefused> {
        match self {
            Self::SpotlightRadius => {
                appearance.spotlight.radius = number_in(value, &SPOTLIGHT_RADIUS_RANGE)?;
            }
            Self::SpotlightDarkness => {
                appearance.spotlight.darkness = number_in(value, &SPOTLIGHT_DARKNESS_RANGE)?;
            }
            Self::ZoomStart => {
                let tenths = number_in(value, &ZOOM_START_RANGE)?;
                appearance.zoom.start_tenths = snap_zoom_start(tenths);
            }
            Self::AnnotationsColor => appearance.annotations.color = color_from(value)?,
            Self::AnnotationsThickness => {
                appearance.annotations.thickness = number_in(value, &ANNOTATION_THICKNESS_RANGE)?;
            }
            Self::CameraShape => appearance.camera.shape = shape_from(value)?,
            _ => self.apply_effect(appearance, value)?,
        }
        Ok(())
    }

    /// Les réglages de l'anneau, des clics et des touches.
    fn apply_effect(
        self,
        appearance: &mut Appearance,
        value: &SettingValue,
    ) -> Result<(), SettingRefused> {
        let (ring, clicks, keys) = (
            &mut appearance.ring,
            &mut appearance.clicks,
            &mut appearance.keys,
        );
        match self {
            Self::RingColor => ring.color = color_from(value)?,
            Self::RingSize => ring.size = number_in(value, &RING_SIZE_RANGE)?,
            Self::RingThickness => ring.thickness = number_in(value, &RING_THICKNESS_RANGE)?,
            Self::RingOpacity => ring.opacity = number_in(value, &RING_OPACITY_RANGE)?,
            Self::ClicksLeftColor => clicks.left_color = color_from(value)?,
            Self::ClicksRightColor => clicks.right_color = color_from(value)?,
            Self::ClicksSize => clicks.size = number_in(value, &CLICK_SIZE_RANGE)?,
            Self::ClicksDuration => clicks.duration_ms = number_in(value, &CLICK_DURATION_RANGE)?,
            Self::KeysPosition => keys.position = position_from(value)?,
            Self::KeysTextSize => keys.text_size = number_in(value, &KEYS_TEXT_SIZE_RANGE)?,
            Self::KeysDuration => keys.duration_ms = number_in(value, &KEYS_DURATION_RANGE)?,
            Self::SpotlightRadius
            | Self::SpotlightDarkness
            | Self::ZoomStart
            | Self::AnnotationsColor
            | Self::AnnotationsThickness
            | Self::CameraShape => {}
        }
        Ok(())
    }
}

fn color_from(value: &SettingValue) -> Result<PaletteColor, SettingRefused> {
    match value {
        SettingValue::Choice(id) => PaletteColor::from_id(id).ok_or(SettingRefused),
        SettingValue::Number(_) => Err(SettingRefused),
    }
}

fn position_from(value: &SettingValue) -> Result<KeysPosition, SettingRefused> {
    match value {
        SettingValue::Choice(id) => KeysPosition::from_id(id).ok_or(SettingRefused),
        SettingValue::Number(_) => Err(SettingRefused),
    }
}

fn shape_from(value: &SettingValue) -> Result<BubbleShape, SettingRefused> {
    match value {
        SettingValue::Choice(id) => BubbleShape::from_id(id).ok_or(SettingRefused),
        SettingValue::Number(_) => Err(SettingRefused),
    }
}

fn number_in(value: &SettingValue, range: &RangeInclusive<u16>) -> Result<u16, SettingRefused> {
    match value {
        SettingValue::Number(number) => {
            let bounded = (*number).clamp(i64::from(*range.start()), i64::from(*range.end()));
            Ok(u16::try_from(bounded).unwrap_or(*range.start()))
        }
        SettingValue::Choice(_) => Err(SettingRefused),
    }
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
    fn numbers_are_bounded_when_received() {
        let mut appearance = Appearance::tutorial();
        Setting::RingSize
            .apply(&mut appearance, &SettingValue::Number(999))
            .unwrap();
        Setting::RingThickness
            .apply(&mut appearance, &SettingValue::Number(-5))
            .unwrap();
        assert_eq!(appearance.ring.size, 96);
        assert_eq!(appearance.ring.thickness, 2);
    }

    #[test]
    fn wrong_kind_or_unknown_color_is_refused_and_changes_nothing() {
        let mut appearance = Appearance::tutorial();
        let by_text = Setting::RingSize.apply(&mut appearance, &SettingValue::Choice("12".into()));
        let by_number = Setting::RingColor.apply(&mut appearance, &SettingValue::Number(3));
        let unknown =
            Setting::RingColor.apply(&mut appearance, &SettingValue::Choice("kaki".into()));
        assert_eq!([by_text, by_number, unknown], [Err(SettingRefused); 3]);
        assert_eq!(appearance, Appearance::tutorial());
    }

    #[test]
    fn palette_ids_match_the_names_written_in_the_file() {
        for color in PaletteColor::ALL {
            let written = serde_json::to_string(&color).unwrap();
            assert_eq!(written, format!("\"{}\"", color.id()));
            assert_eq!(PaletteColor::from_id(color.id()), Some(color));
        }
        assert_eq!(palette_entries().len(), PaletteColor::ALL.len());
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

    #[test]
    fn clicks_and_keys_numbers_are_bounded_when_received() {
        let mut appearance = Appearance::tutorial();
        let numbers = [
            (Setting::ClicksSize, 5),
            (Setting::ClicksDuration, 9000),
            (Setting::KeysTextSize, 99),
            (Setting::KeysDuration, 0),
        ];
        for (setting, value) in numbers {
            setting.apply(&mut appearance, &number(value)).unwrap();
        }
        assert_eq!(
            (appearance.clicks.size, appearance.clicks.duration_ms),
            (40, 800)
        );
        assert_eq!(
            (appearance.keys.text_size, appearance.keys.duration_ms),
            (48, 1000)
        );
    }

    #[test]
    fn projector_zoom_and_annotation_numbers_are_bounded_when_received() {
        let mut appearance = Appearance::tutorial();
        let numbers = [
            (Setting::SpotlightRadius, 5),
            (Setting::SpotlightDarkness, 100),
            (Setting::ZoomStart, 17),
            (Setting::AnnotationsThickness, 99),
        ];
        for (setting, value) in numbers {
            setting.apply(&mut appearance, &number(value)).unwrap();
        }
        assert_eq!(
            (appearance.spotlight.radius, appearance.spotlight.darkness),
            (100, 90)
        );
        assert_eq!(
            appearance.zoom.start_tenths, 15,
            "17 tombe sur la grille : 1,5"
        );
        assert_eq!(appearance.annotations.thickness, 12);
        Setting::ZoomStart
            .apply(&mut appearance, &number(1000))
            .unwrap();
        assert_eq!(appearance.zoom.start_tenths, 40);
    }

    #[test]
    fn bubble_shape_takes_two_names_only_and_resets_to_round() {
        let mut appearance = Appearance::tutorial();
        let square = SettingValue::Choice("rounded_square".into());
        Setting::CameraShape
            .apply(&mut appearance, &square)
            .unwrap();
        assert_eq!(appearance.camera.shape, BubbleShape::RoundedSquare);
        let unknown =
            Setting::CameraShape.apply(&mut appearance, &SettingValue::Choice("etoile".into()));
        let by_number = Setting::CameraShape.apply(&mut appearance, &number(1));
        assert_eq!([unknown, by_number], [Err(SettingRefused); 2]);
        appearance.reset(Section::Camera);
        assert_eq!(appearance, Appearance::tutorial());
    }

    fn number(value: i64) -> SettingValue {
        SettingValue::Number(value)
    }
}
