// L'apparence du texte du prompteur : police, taille, couleurs, marges, estompage, ligne de repère,
// miroir et opacités (fenêtre, fond, texte). Mêmes champs, bornes et valeurs d'origine que le projet « prompter »
// (`appearanceSchema`), plus les opacités propres à Wouzz. JSON en camelCase, comme la page.

use serde::{Deserialize, Serialize};

use super::prompter_check::{
    MAX_FONT_CHARS, PreferencesError, check_color, check_int, check_range, check_style_text,
};

pub const FONT_SIZE: (f64, f64) = (8.0, 400.0);
pub const LINE_HEIGHT: (f64, f64) = (0.8, 4.0);
pub const MAX_LINES: (u8, u8) = (1, 30);
pub const PADDING_X: (f64, f64) = (0.0, 600.0);
pub const PERCENT: (f64, f64) = (0.0, 100.0);
/// Opacité de la fenêtre : jamais sous 20 %, pour que le prompteur ne devienne pas invisible.
pub const WINDOW_OPACITY: (f64, f64) = (0.2, 1.0);

/// Opacité du fond : de transparent (0) à plein (1).
pub const BACKGROUND_OPACITY: (f64, f64) = (0.0, 1.0);
/// Opacité du texte : jamais sous 20 %, pour que le texte reste lisible.
pub const TEXT_OPACITY: (f64, f64) = (0.2, 1.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
}

/// Estompage du haut et du bas, en pour cent de la hauteur.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mask {
    pub top: f64,
    pub bottom: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CueLine {
    pub visible: bool,
    pub position: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrompterAppearance {
    pub background: String,
    pub font_family: String,
    pub font_size: f64,
    pub line_height: f64,
    pub text_color: String,
    pub max_lines: u8,
    pub align: Align,
    pub padding_x: f64,
    pub mask: Mask,
    pub cue_line: CueLine,
    pub mirror: bool,
    /// Absente d'un fichier écrit avant ce réglage : fenêtre pleinement opaque.
    #[serde(default = "full_opacity")]
    pub window_opacity: f64,
    /// Absente d'un fichier écrit avant ce réglage : fond plein.
    #[serde(default = "full_opacity")]
    pub background_opacity: f64,
    /// Absente d'un fichier écrit avant ce réglage : texte plein.
    #[serde(default = "full_opacity")]
    pub text_opacity: f64,
}

fn full_opacity() -> f64 {
    WINDOW_OPACITY.1
}

impl Default for PrompterAppearance {
    fn default() -> Self {
        Self {
            background: "#0a0a0a".to_string(),
            font_family: "Inter".to_string(),
            font_size: 48.0,
            line_height: 1.5,
            text_color: "#f5f5f5".to_string(),
            max_lines: 5,
            align: Align::Center,
            padding_x: 64.0,
            mask: Mask {
                top: 25.0,
                bottom: 25.0,
            },
            cue_line: CueLine {
                visible: true,
                position: 50.0,
            },
            mirror: false,
            window_opacity: full_opacity(),
            background_opacity: full_opacity(),
            text_opacity: full_opacity(),
        }
    }
}

impl PrompterAppearance {
    pub fn validate(&self) -> Result<(), PreferencesError> {
        check_color("Fond", &self.background)?;
        check_style_text("Police", &self.font_family, MAX_FONT_CHARS)?;
        check_range("Taille du texte", self.font_size, FONT_SIZE.0, FONT_SIZE.1)?;
        check_range("Interligne", self.line_height, LINE_HEIGHT.0, LINE_HEIGHT.1)?;
        check_color("Couleur du texte", &self.text_color)?;
        check_int("Lignes visibles", self.max_lines, MAX_LINES.0, MAX_LINES.1)?;
        check_range("Marges", self.padding_x, PADDING_X.0, PADDING_X.1)?;
        check_range("Estompage du haut", self.mask.top, PERCENT.0, PERCENT.1)?;
        check_range("Estompage du bas", self.mask.bottom, PERCENT.0, PERCENT.1)?;
        check_range(
            "Position de la ligne de repère",
            self.cue_line.position,
            PERCENT.0,
            PERCENT.1,
        )?;
        check_range(
            "Opacité de la fenêtre",
            self.window_opacity,
            WINDOW_OPACITY.0,
            WINDOW_OPACITY.1,
        )?;
        check_range(
            "Opacité du fond",
            self.background_opacity,
            BACKGROUND_OPACITY.0,
            BACKGROUND_OPACITY.1,
        )?;
        check_range(
            "Opacité du texte",
            self.text_opacity,
            TEXT_OPACITY.0,
            TEXT_OPACITY.1,
        )
    }
}
