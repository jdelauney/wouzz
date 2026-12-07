// Le nom que le créateur donne à sa vidéo : un nom accepté (`VideoName`) ou la raison du refus.
// Règle pure, sans accès aux fichiers : elle est vérifiée dans le cœur, jamais seulement dans la
// fenêtre. Un `VideoName` accepté ne contient ni séparateur de dossier ni caractère interdit : il
// ne peut donc désigner qu'un fichier du dossier de la vidéo, jamais en sortir.

/// L'extension que Wouzz ajoute (et garde) : le créateur ne la choisit pas.
const EXTENSION: &str = ".mp4";
/// Caractères que Windows refuse dans un nom de fichier.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
const FORBIDDEN_LIST: &str = "\\ / : * ? \" < > |";
/// Noms de périphériques de Windows, réservés avec ou sans extension.
const RESERVED: [&str; 8] = [
    "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", "COM0", "LPT0",
];
/// Chiffres qui suivent « COM » ou « LPT » : 1 à 9, et les exposants ¹ ² ³ que Windows réserve aussi.
const DEVICE_NUMBERS: [char; 12] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³'];
/// Nombre de noms voisins essayés pour proposer un nom libre.
const MAX_SUGGESTIONS: u32 = 100;
/// Longueur maximale du nom (sans extension), en caractères : bien en dessous des limites de Windows.
const MAX_CHARS: usize = 120;

/// Pourquoi un nom est refusé, dit en français pour le créateur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameRefusal {
    Empty,
    ForbiddenChar(char),
    Reserved(String),
    BadEnd,
    TooLong,
}

impl NameRefusal {
    pub fn message(&self) -> String {
        match self {
            Self::Empty => "Donnez un nom à la vidéo avant de valider.".to_string(),
            Self::ForbiddenChar(c) if c.is_control() => {
                "Le nom contient un caractère invisible que Windows refuse. Retirez-le.".to_string()
            }
            Self::ForbiddenChar(c) => format!(
                "Le caractère « {c} » est interdit dans un nom de vidéo. Retirez-le, ainsi que {FORBIDDEN_LIST}."
            ),
            Self::Reserved(name) => {
                format!("« {name} » est un nom réservé par Windows. Choisissez-en un autre.")
            }
            Self::BadEnd => {
                "Un nom ne peut pas être « . » ou « .. », ni finir par un point ou une espace."
                    .to_string()
            }
            Self::TooLong => {
                format!("Ce nom est trop long : gardez-le sous {MAX_CHARS} caractères.")
            }
        }
    }
}

/// Un nom de vidéo accepté, sans l'extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoName(String);

impl VideoName {
    /// Vérifie ce que le créateur a tapé. Les espaces de bord sont retirés ; si le créateur tape
    /// lui-même « .mp4 » à la fin, il n'est pas doublé (« x.mp4 » donne « x.mp4 », pas « x.mp4.mp4 »).
    pub fn parse(input: &str) -> Result<Self, NameRefusal> {
        let trimmed = input.trim();
        let stem = strip_extension(trimmed).trim_end();
        if stem.is_empty() {
            return Err(NameRefusal::Empty);
        }
        if let Some(bad) = stem
            .chars()
            .find(|c| FORBIDDEN.contains(c) || c.is_control())
        {
            return Err(NameRefusal::ForbiddenChar(bad));
        }
        if stem.ends_with('.') {
            return Err(NameRefusal::BadEnd);
        }
        if is_reserved(stem) {
            return Err(NameRefusal::Reserved(stem.to_string()));
        }
        if stem.chars().count() > MAX_CHARS {
            return Err(NameRefusal::TooLong);
        }
        Ok(Self(stem.to_string()))
    }

    /// Le nom du fichier, extension comprise (`TCD – épisode 1.mp4`).
    pub fn file_name(&self) -> String {
        format!("{}{EXTENSION}", self.0)
    }

    /// Le nom, sans l'extension.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Le premier nom voisin que `is_taken` ne refuse pas : le numéro final est augmenté
    /// (« épisode 1 » donne « épisode 2 »), ou « 2 » est ajouté. `None` après `MAX_SUGGESTIONS`
    /// essais, ou si le nom devient trop long.
    pub fn free_variant(&self, is_taken: impl Fn(&VideoName) -> bool) -> Option<VideoName> {
        let (base, number) = split_trailing_number(&self.0);
        (number + 1..=number + MAX_SUGGESTIONS)
            .map(|next| VideoName::parse(&format!("{base} {next}")))
            .take_while(Result::is_ok)
            .flatten()
            .find(|candidate| !is_taken(candidate))
    }
}

/// « TCD – épisode 12 » donne (« TCD – épisode », 12) ; sans numéro final séparé par une espace,
/// le nom entier et 1.
fn split_trailing_number(stem: &str) -> (&str, u32) {
    stem.rsplit_once(' ')
        .and_then(|(base, tail)| Some((base, tail.parse::<u32>().ok()?)))
        .filter(|(_, number)| *number < 1_000_000)
        .unwrap_or((stem, 1))
}

fn strip_extension(name: &str) -> &str {
    let split = name.len().saturating_sub(EXTENSION.len());
    match name.get(split..) {
        Some(tail) if tail.eq_ignore_ascii_case(EXTENSION) => &name[..split],
        _ => name,
    }
}

/// `CON`, `PRN`, `AUX`, `NUL`, `CONIN$`, `CONOUT$`, `COM0`, `LPT0`, `COM1`–`COM9`, `LPT1`–`LPT9` (et leurs exposants
/// ¹ ² ³) : seuls ou suivis d'une extension, quelle que soit la casse (Windows lit « con.txt »
/// comme le périphérique).
fn is_reserved(stem: &str) -> bool {
    let first = stem.split('.').next().unwrap_or(stem).trim_end();
    let upper = first.to_uppercase();
    if RESERVED.contains(&upper.as_str()) {
        return true;
    }
    let numbered = upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"));
    numbered.is_some_and(|digit| {
        let mut chars = digit.chars();
        matches!((chars.next(), chars.next()), (Some(c), None) if DEVICE_NUMBERS.contains(&c))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_name(input: &str) -> Result<String, NameRefusal> {
        VideoName::parse(input).map(|name| name.file_name())
    }

    #[test]
    fn accepts_a_normal_name_and_adds_the_extension() {
        assert_eq!(
            file_name("TCD – épisode 1").as_deref(),
            Ok("TCD – épisode 1.mp4")
        );
        assert_eq!(
            file_name("  Ventes 2026  ").as_deref(),
            Ok("Ventes 2026.mp4")
        );
    }

    #[test]
    fn does_not_double_the_extension() {
        assert_eq!(file_name("x.mp4").as_deref(), Ok("x.mp4"));
        assert_eq!(file_name("x.MP4 ").as_deref(), Ok("x.mp4"));
        assert_eq!(file_name("a.b").as_deref(), Ok("a.b.mp4"));
    }

    #[test]
    fn refuses_an_empty_name() {
        assert_eq!(file_name(""), Err(NameRefusal::Empty));
        assert_eq!(file_name("   "), Err(NameRefusal::Empty));
        assert_eq!(file_name(".mp4"), Err(NameRefusal::Empty));
    }

    #[test]
    fn refuses_forbidden_characters_and_separators() {
        for input in [
            "TCD : épisode 1",
            "Ventes/2026",
            "..\\x",
            "a*b",
            "a?b",
            "a|b",
            "a\"b",
        ] {
            assert!(
                matches!(file_name(input), Err(NameRefusal::ForbiddenChar(_))),
                "{input}"
            );
        }
        assert!(matches!(
            file_name("a\u{7}b"),
            Err(NameRefusal::ForbiddenChar(_))
        ));
    }

    #[test]
    fn refuses_reserved_names_with_or_without_extension() {
        for input in [
            "CON",
            "con",
            "Nul",
            "aux.txt",
            "COM1",
            "lpt9",
            "COM3.log",
            "CONIN$",
            "conout$.txt",
            "COM0",
            "lpt0.txt",
            "COM¹",
            "lpt²",
            "COM³.log",
        ] {
            assert!(
                matches!(file_name(input), Err(NameRefusal::Reserved(_))),
                "{input}"
            );
        }
        assert!(file_name("COM10").is_ok());
        assert!(file_name("console").is_ok());
    }

    fn suggestion(input: &str, taken: &[&str]) -> Option<String> {
        let taken: Vec<String> = taken.iter().map(|name| format!("{name}.mp4")).collect();
        VideoName::parse(input)
            .unwrap()
            .free_variant(|candidate| taken.contains(&candidate.file_name()))
            .map(|variant| variant.as_str().to_string())
    }

    #[test]
    fn suggests_the_next_number_or_adds_one() {
        assert_eq!(
            suggestion("TCD – épisode 1", &[]).as_deref(),
            Some("TCD – épisode 2")
        );
        assert_eq!(
            suggestion("TCD – épisode 1", &["TCD – épisode 2"]).as_deref(),
            Some("TCD – épisode 3")
        );
        assert_eq!(suggestion("Ventes", &[]).as_deref(), Some("Ventes 2"));
        assert_eq!(
            suggestion("2026-12-06 14-32", &[]).as_deref(),
            Some("2026-12-06 14-32 2")
        );
    }

    #[test]
    fn gives_up_when_no_close_name_is_free_or_the_name_gets_too_long() {
        let name = VideoName::parse("Ventes").unwrap();
        assert_eq!(name.free_variant(|_| true), None);
        let long = VideoName::parse(&"a".repeat(MAX_CHARS)).unwrap();
        assert_eq!(long.free_variant(|_| false), None);
    }

    #[test]
    fn refuses_dots_and_trailing_dot() {
        assert_eq!(file_name("."), Err(NameRefusal::BadEnd));
        assert_eq!(file_name(".."), Err(NameRefusal::BadEnd));
        assert_eq!(file_name("x."), Err(NameRefusal::BadEnd));
    }

    #[test]
    fn refuses_a_name_that_is_too_long() {
        assert_eq!(file_name(&"a".repeat(121)), Err(NameRefusal::TooLong));
        assert!(file_name(&"a".repeat(120)).is_ok());
    }
}
