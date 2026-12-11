// Les contrôles communs aux préférences du prompteur : un nombre fini dans ses bornes, un texte de style
// (couleur, police) sûr. Le cœur revérifie tout ce que la page envoie ; l'interface ne fait que répéter.

use std::fmt;

/// Pourquoi des préférences sont refusées : le réglage en cause, dit avec son nom d'écran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferencesError {
    OutOfRange(&'static str),
    BadText(&'static str),
    Unreadable,
}

impl fmt::Display for PreferencesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange(field) => write!(
                formatter,
                "Le réglage « {field} » est hors des bornes autorisées. Les anciennes préférences sont gardées."
            ),
            Self::BadText(field) => write!(
                formatter,
                "Le réglage « {field} » n'est pas une valeur acceptée. Les anciennes préférences sont gardées."
            ),
            Self::Unreadable => formatter.write_str(
                "Ces préférences ne sont pas lisibles. Les anciennes préférences sont gardées.",
            ),
        }
    }
}

/// Longueur maximale d'une couleur, en caractères.
pub const MAX_COLOR_CHARS: usize = 64;
/// Longueur maximale d'un nom de police, en caractères.
pub const MAX_FONT_CHARS: usize = 100;
/// Caractères qui permettraient de sortir d'une valeur de style (CSS) : refusés partout.
const FORBIDDEN_STYLE_CHARS: &str = ";{}<>";

/// Un nombre fini compris entre `min` et `max` (bornes comprises). Un `NaN` ou un infini est refusé.
pub fn check_range(
    field: &'static str,
    value: f64,
    min: f64,
    max: f64,
) -> Result<(), PreferencesError> {
    if value.is_finite() && (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(PreferencesError::OutOfRange(field))
    }
}

/// Un entier compris entre `min` et `max`.
pub fn check_int(field: &'static str, value: u8, min: u8, max: u8) -> Result<(), PreferencesError> {
    check_range(field, f64::from(value), f64::from(min), f64::from(max))
}

/// Un texte de style : non vide, au plus `max_chars` caractères, sans caractère de contrôle ni `;{}<>`.
pub fn check_style_text(
    field: &'static str,
    value: &str,
    max_chars: usize,
) -> Result<(), PreferencesError> {
    let is_safe = !value.trim().is_empty()
        && value.chars().count() <= max_chars
        && !value
            .chars()
            .any(|c| c.is_control() || FORBIDDEN_STYLE_CHARS.contains(c));
    if is_safe {
        Ok(())
    } else {
        Err(PreferencesError::BadText(field))
    }
}

/// Une couleur : texte de style d'au plus `MAX_COLOR_CHARS` caractères.
pub fn check_color(field: &'static str, value: &str) -> Result<(), PreferencesError> {
    check_style_text(field, value, MAX_COLOR_CHARS)
}
