// Le numéro d'une version de Wouzz, « X.Y.Z » : le lire et le comparer. Ne dépend de rien.

use std::fmt;

/// Trois nombres, comparés l'un après l'autre (l'ordre des champs fait l'ordre : 0.10.0 > 0.9.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AppVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl AppVersion {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Lit « v0.3.0 » ou « 0.3.0 ». Tout le reste (préversion, deux nombres, texte) est refusé :
    /// une version annoncée doit être une version que Wouzz sait comparer.
    pub fn parse(text: &str) -> Option<Self> {
        let mut numbers = text.strip_prefix('v').unwrap_or(text).split('.');
        let version = Self::new(
            parse_number(numbers.next()?)?,
            parse_number(numbers.next()?)?,
            parse_number(numbers.next()?)?,
        );
        numbers.next().is_none().then_some(version)
    }
}

/// Des chiffres seulement : `u64::from_str` accepterait aussi « +1 ».
fn parse_number(text: &str) -> Option<u64> {
    let is_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    if is_digits { text.parse().ok() } else { None }
}

impl fmt::Display for AppVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}
