// Ce que le créateur choisit dans la fenêtre d'export : un profil et la vidéo à exporter. La page
// envoie deux mots d'une liste fermée, jamais un chemin : tout autre mot est refusé.

use super::export_profile::ExportProfile;

/// La vidéo d'origine, ou sa version sous-titrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportSource {
    Original,
    Subtitled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportChoice {
    pub profile: ExportProfile,
    pub source: ExportSource,
}

impl ExportChoice {
    /// `None` : profil ou vidéo inconnus, ou version sous-titrée demandée alors qu'il n'y en a pas.
    pub fn parse(profile_id: &str, source: &str, has_subtitled: bool) -> Option<Self> {
        let source = match source {
            "original" => ExportSource::Original,
            "subtitled" if has_subtitled => ExportSource::Subtitled,
            _ => return None,
        };
        let profile = ExportProfile::by_id(profile_id)?;
        Some(Self { profile, source })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_words_are_refused() {
        let choice = ExportChoice::parse("light", "subtitled", true).expect("choix");
        assert_eq!(choice.profile, ExportProfile::LIGHT);
        assert_eq!(choice.source, ExportSource::Subtitled);

        assert_eq!(ExportChoice::parse("4k", "original", true), None);
        assert_eq!(ExportChoice::parse("light", "C:\\a.mp4", true), None);
        assert_eq!(ExportChoice::parse("light", "subtitled", false), None);
    }
}
