// Les réglages que la page peut changer (`Setting`) et la valeur reçue (`SettingValue`) : une liste
// fermée, bornée à la réception, rangée par rubrique. Pur calcul, sans Windows ni disque.

use std::ops::RangeInclusive;

use serde::de::IntoDeserializer;
use serde::{Deserialize, Serialize};

use crate::features::camera::domain::bubble_shape::{BubbleShape, PortraitRatio};
use crate::features::overlay::domain::annotation_shape::AnnotationShape;

use super::appearance::{Appearance, RING_OPACITY_RANGE, RING_SIZE_RANGE, RING_THICKNESS_RANGE};
use super::border_color::BorderColor;
use super::camera_appearance::{BORDER_WIDTH_RANGE, CORNER_PERCENT_RANGE};
use super::effects_appearance::{
    CLICK_DURATION_RANGE, CLICK_SIZE_RANGE, KEYS_DURATION_RANGE, KEYS_TEXT_SIZE_RANGE, KeysPosition,
};
use super::palette::PaletteColor;
use super::tools_appearance::{
    ANNOTATION_THICKNESS_RANGE, SPOTLIGHT_DARKNESS_RANGE, SPOTLIGHT_RADIUS_RANGE, ZOOM_START_RANGE,
    snap_clear_after, snap_zoom_start,
};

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
    AnnotationsShape,
    AnnotationsClearAfter,
    CameraShape,
    CameraPortraitRatio,
    CameraShadow,
    CameraBorderWidth,
    CameraBorderColor,
    CameraCorner,
    CameraStickToEdge,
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
            Self::AnnotationsShape => appearance.annotations.shape = annotation_shape_from(value)?,
            Self::AnnotationsClearAfter => {
                appearance.annotations.clear_after_secs = clear_after_from(value)?;
            }
            Self::CameraShape => appearance.camera.shape = shape_from(value)?,
            Self::CameraPortraitRatio => appearance.camera.portrait_ratio = ratio_from(value)?,
            Self::CameraShadow => appearance.camera.shadow = switch_from(value)?,
            Self::CameraBorderWidth => {
                appearance.camera.border_width = number_in(value, &BORDER_WIDTH_RANGE)?;
            }
            Self::CameraBorderColor => appearance.camera.border_color = border_color_from(value)?,
            Self::CameraCorner => {
                appearance.camera.corner_percent = number_in(value, &CORNER_PERCENT_RANGE)?;
            }
            Self::CameraStickToEdge => appearance.camera.stick_to_edge = switch_from(value)?,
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
            | Self::AnnotationsShape
            | Self::AnnotationsClearAfter
            | Self::CameraShape
            | Self::CameraPortraitRatio
            | Self::CameraShadow
            | Self::CameraBorderWidth
            | Self::CameraBorderColor
            | Self::CameraCorner
            | Self::CameraStickToEdge => {}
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

/// La couleur du contour : Graphite ou une pastille de la palette, rien d'autre.
fn border_color_from(value: &SettingValue) -> Result<BorderColor, SettingRefused> {
    match value {
        SettingValue::Choice(id) => BorderColor::from_id(id).ok_or(SettingRefused),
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

fn ratio_from(value: &SettingValue) -> Result<PortraitRatio, SettingRefused> {
    match value {
        SettingValue::Choice(id) => PortraitRatio::from_id(id).ok_or(SettingRefused),
        SettingValue::Number(_) => Err(SettingRefused),
    }
}

/// Un interrupteur : 0 (éteint) ou 1 (allumé), rien d'autre.
fn switch_from(value: &SettingValue) -> Result<bool, SettingRefused> {
    match value {
        SettingValue::Number(0) => Ok(false),
        SettingValue::Number(1) => Ok(true),
        _ => Err(SettingRefused),
    }
}

fn annotation_shape_from(value: &SettingValue) -> Result<AnnotationShape, SettingRefused> {
    match value {
        SettingValue::Choice(id) => {
            let named: Result<AnnotationShape, serde::de::value::Error> =
                AnnotationShape::deserialize(id.as_str().into_deserializer());
            named.map_err(|_| SettingRefused)
        }
        SettingValue::Number(_) => Err(SettingRefused),
    }
}

/// Le délai d'effacement : un nombre hors bornes est ramené à la plus proche (0 ou moins = « Jamais »).
fn clear_after_from(value: &SettingValue) -> Result<u16, SettingRefused> {
    match value {
        SettingValue::Number(seconds) => Ok(snap_clear_after(*seconds)),
        SettingValue::Choice(_) => Err(SettingRefused),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::settings::domain::appearance::Section;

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

    // US-038 – « Coller au bord » : seulement 0 ou 1, tout le reste est refusé et ne change rien
    #[test]
    fn stick_to_edge_accepts_only_zero_or_one() {
        let mut appearance = Appearance::tutorial();
        let refused = [
            SettingValue::Number(2),
            SettingValue::Number(-1),
            SettingValue::Choice("oui".into()),
        ]
        .map(|value| Setting::CameraStickToEdge.apply(&mut appearance, &value));
        assert_eq!(refused, [Err(SettingRefused); 3]);
        assert!(!appearance.camera.stick_to_edge);
        Setting::CameraStickToEdge
            .apply(&mut appearance, &SettingValue::Number(1))
            .unwrap();
        assert!(appearance.camera.stick_to_edge);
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

    #[test]
    fn portrait_ratio_takes_three_names_only_and_is_kept_when_the_shape_changes() {
        let mut appearance = Appearance::tutorial();
        let wide = SettingValue::Choice("9_16".into());
        Setting::CameraPortraitRatio
            .apply(&mut appearance, &wide)
            .unwrap();
        let portrait = SettingValue::Choice("portrait".into());
        Setting::CameraShape
            .apply(&mut appearance, &portrait)
            .unwrap();
        assert_eq!(appearance.camera.bubble_shape().width_for(400), 225);
        let round = SettingValue::Choice("round".into());
        Setting::CameraShape.apply(&mut appearance, &round).unwrap();
        assert_eq!(
            appearance.camera.portrait_ratio,
            PortraitRatio::NineSixteenths
        );
        let unknown = SettingValue::Choice("2_1".into());
        let refused = [
            Setting::CameraPortraitRatio.apply(&mut appearance, &unknown),
            Setting::CameraPortraitRatio.apply(&mut appearance, &number(34)),
        ];
        assert_eq!(refused, [Err(SettingRefused); 2]);
        assert_eq!(
            appearance.camera.portrait_ratio,
            PortraitRatio::NineSixteenths
        );
        appearance.reset(Section::Camera);
        assert_eq!(
            appearance.camera.portrait_ratio,
            PortraitRatio::ThreeFourths
        );
    }

    #[test]
    fn bubble_border_is_bounded_taken_from_a_closed_list_and_reset() {
        let mut appearance = Appearance::tutorial();
        Setting::CameraBorderWidth
            .apply(&mut appearance, &number(-1))
            .unwrap();
        assert_eq!(appearance.camera.border_width, 0);
        Setting::CameraBorderWidth
            .apply(&mut appearance, &number(13))
            .unwrap();
        assert_eq!(appearance.camera.border_width, 12);
        let white = SettingValue::Choice("blanc".into());
        Setting::CameraBorderColor
            .apply(&mut appearance, &white)
            .unwrap();
        let graphite = SettingValue::Choice("graphite".into());
        let refused = [
            Setting::CameraBorderColor.apply(&mut appearance, &SettingValue::Choice("kaki".into())),
            Setting::CameraBorderColor.apply(&mut appearance, &number(2)),
            Setting::CameraBorderWidth.apply(&mut appearance, &SettingValue::Choice("6".into())),
            Setting::RingColor.apply(&mut appearance, &graphite),
        ];
        assert_eq!(refused, [Err(SettingRefused); 4]);
        assert_eq!(
            appearance.camera.border_color,
            BorderColor::Palette(PaletteColor::Blanc)
        );
        appearance.reset(Section::Camera);
        assert_eq!(appearance, Appearance::tutorial());
        assert_eq!(appearance.camera.border_width, 3);
    }

    #[test]
    fn bubble_corner_is_bounded_and_the_camera_reset_brings_back_the_whole_frame() {
        let mut appearance = Appearance::tutorial();
        Setting::CameraCorner
            .apply(&mut appearance, &number(-5))
            .unwrap();
        assert_eq!(appearance.camera.corner_percent, 0);
        Setting::CameraCorner
            .apply(&mut appearance, &number(150))
            .unwrap();
        assert_eq!(appearance.camera.corner_percent, 100);
        let refused =
            Setting::CameraCorner.apply(&mut appearance, &SettingValue::Choice("a".into()));
        assert_eq!(refused, Err(SettingRefused));
        Setting::CameraShape
            .apply(&mut appearance, &SettingValue::Choice("rectangle".into()))
            .unwrap();
        Setting::CameraBorderWidth
            .apply(&mut appearance, &number(9))
            .unwrap();
        appearance.reset(Section::Camera);
        assert_eq!(appearance, Appearance::tutorial());
        assert_eq!(appearance.camera.corner_percent, 44);
        assert_eq!(appearance.camera.border_width, 3);
    }

    fn number(value: i64) -> SettingValue {
        SettingValue::Number(value)
    }
}
