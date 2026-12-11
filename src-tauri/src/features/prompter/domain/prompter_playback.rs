// La lecture du prompteur : vitesse, granularité, mouvement, compte à rebours, calques de la lecture par
// ligne, couleurs des mots et surligneur. Mêmes champs, bornes et valeurs d'origine que le projet
// « prompter » (`playbackSchema`). JSON en camelCase, comme la page.

use serde::{Deserialize, Serialize};

use super::prompter_check::{PreferencesError, check_color, check_int, check_range};

pub const WPM: (f64, f64) = (20.0, 600.0);
pub const COUNTDOWN_SEC: (u8, u8) = (0, 10);
pub const OPACITY: (f64, f64) = (0.0, 1.0);
pub const BAND_HEIGHT: (f64, f64) = (1.0, 100.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Granularity {
    Word,
    Line,
    Karaoke,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    Scroll,
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    Word,
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Difference,
    Luminosity,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerStyle {
    pub color: String,
    pub opacity: f64,
    pub blend_mode: BlendMode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BandStyle {
    #[serde(flatten)]
    pub style: LayerStyle,
    /// En pour cent de la hauteur de la fenêtre.
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VerticalLayers {
    pub read: LayerStyle,
    pub band: BandStyle,
    pub ahead: LayerStyle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TokenColors {
    pub spoken: String,
    pub current: String,
    pub ahead: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Highlight {
    pub enabled: bool,
    pub scope: Scope,
    pub fill: String,
    /// « auto » ou une couleur.
    pub text_on_fill: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrompterPlayback {
    pub wpm: f64,
    pub granularity: Granularity,
    pub motion: Motion,
    pub countdown_sec: u8,
    pub vertical_layers: VerticalLayers,
    pub token_colors: TokenColors,
    pub highlight: Highlight,
}

fn layer(color: &str, opacity: f64, blend_mode: BlendMode) -> LayerStyle {
    LayerStyle {
        color: color.to_string(),
        opacity,
        blend_mode,
    }
}

impl Default for PrompterPlayback {
    fn default() -> Self {
        Self {
            wpm: 140.0,
            granularity: Granularity::Line,
            motion: Motion::Scroll,
            countdown_sec: 3,
            vertical_layers: VerticalLayers {
                read: layer("#000000", 0.6, BlendMode::Normal),
                band: BandStyle {
                    style: layer("#ffffff", 0.06, BlendMode::Overlay),
                    height: 10.0,
                },
                ahead: layer("#000000", 0.35, BlendMode::Normal),
            },
            token_colors: TokenColors {
                spoken: "#6b7280".to_string(),
                current: "#ffffff".to_string(),
                ahead: "#d4d4d8".to_string(),
            },
            highlight: Highlight {
                enabled: false,
                scope: Scope::Word,
                fill: "#2563eb".to_string(),
                text_on_fill: "auto".to_string(),
            },
        }
    }
}

fn check_layer(field: &'static str, layer: &LayerStyle) -> Result<(), PreferencesError> {
    check_color(field, &layer.color)?;
    check_range(field, layer.opacity, OPACITY.0, OPACITY.1)
}

impl PrompterPlayback {
    pub fn validate(&self) -> Result<(), PreferencesError> {
        check_range("Vitesse", self.wpm, WPM.0, WPM.1)?;
        check_int(
            "Compte à rebours",
            self.countdown_sec,
            COUNTDOWN_SEC.0,
            COUNTDOWN_SEC.1,
        )?;
        let layers = &self.vertical_layers;
        check_layer("Calque lu", &layers.read)?;
        check_layer("Bandeau", &layers.band.style)?;
        check_range(
            "Hauteur du bandeau",
            layers.band.height,
            BAND_HEIGHT.0,
            BAND_HEIGHT.1,
        )?;
        check_layer("Calque à venir", &layers.ahead)?;
        check_color("Couleur des mots dits", &self.token_colors.spoken)?;
        check_color("Couleur du mot en cours", &self.token_colors.current)?;
        check_color("Couleur des mots à venir", &self.token_colors.ahead)?;
        check_color("Remplissage du surligneur", &self.highlight.fill)?;
        check_color("Texte sur le surligneur", &self.highlight.text_on_fill)
    }
}
