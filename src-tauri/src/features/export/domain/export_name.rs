// Noms de l'export d'une vidéo : `<nom> (<profil>).mp4`, puis `<nom> (<profil>) 2.mp4` quand le nom
// est pris, et son fichier de travail `.<nom>.export.part`. Règle pure : l'appelant dit quels noms existent.

use super::export_profile::ExportProfile;

const EXTENSION: &str = "mp4";
/// Reconnaît un fichier de travail quel que soit le profil, personnel compris (même supprimé depuis).
const PART_SUFFIX: &str = ".export.part";

pub struct ExportName;

impl ExportName {
    /// Le premier nom libre pour la vidéo de nom `stem` (sans extension) : un fichier existant n'est
    /// jamais écrasé.
    pub fn free_name(stem: &str, label: &str, is_taken: &dyn Fn(&str) -> bool) -> String {
        let first = format!("{stem} ({label}).{EXTENSION}");
        if !is_taken(&first) {
            return first;
        }
        (2u32..)
            .map(|number| format!("{stem} ({label}) {number}.{EXTENSION}"))
            .find(|candidate| !is_taken(candidate))
            .expect("la suite des numéros est infinie")
    }

    /// Le fichier de travail d'un export : jamais sous le nom final tant qu'il n'est pas complet.
    pub fn part_name(name: &str) -> String {
        format!(".{name}{PART_SUFFIX}")
    }

    /// Vrai pour un fichier de travail d'export, y compris l'ancienne forme `.<nom> (<profil fourni>).mp4.part`.
    pub fn is_part(file_name: &str) -> bool {
        let Some(named) = file_name.strip_prefix('.') else {
            return false;
        };
        if let Some(name) = named.strip_suffix(PART_SUFFIX) {
            return name.ends_with(".mp4");
        }
        let stem = named
            .strip_suffix(".part")
            .and_then(|named| named.strip_suffix(".mp4"));
        stem.is_some_and(|stem| {
            ExportProfile::ALL
                .iter()
                .any(|profile| ends_with_label(stem, profile.label))
        })
    }
}

fn ends_with_label(stem: &str, label: &str) -> bool {
    let unnumbered = match stem.rsplit_once(' ') {
        Some((start, number)) if number.bytes().all(|b| b.is_ascii_digit()) => start,
        _ => stem,
    };
    unnumbered.ends_with(&format!(" ({label})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_export_work_files_are_recognized() {
        for name in [
            ".Tuto (YouTube).mp4.part",
            ".Tuto (YouTube) 12.mp4.part",
            ".Tuto (Formation interne) 2.mp4.export.part",
        ] {
            assert!(ExportName::is_part(name), "{name}");
        }
        for name in [
            "Tuto (YouTube).mp4",
            "Tuto (YouTube).mp4.part",
            ".Tuto (sous-titres).mp4.part",
            ".Tuto (YouTube) copie.mp4.part",
            ".telechargement.part",
        ] {
            assert!(!ExportName::is_part(name), "{name}");
        }
    }
}
