// Les raisons pour lesquelles la webcam ne s'allume pas. Ne dépend ni de Windows ni de Tauri.

use serde::{Deserialize, Serialize};

/// Ce que la page de la bulle dit au cœur : une liste fermée, jamais un texte ni un code brut de
/// la webcam (la page traduit l'erreur de `getUserMedia`, le cœur ne reçoit que ces quatre mots).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CameraProblem {
    /// Aucune webcam branchée (ou débranchée pendant que la bulle était active).
    NotFound,
    /// Une autre application tient la webcam.
    InUse,
    /// Windows refuse l'accès à la caméra (paramètres de confidentialité).
    AccessDenied,
    /// Toute autre erreur.
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::CameraProblem;

    #[test]
    fn problem_is_read_from_a_closed_list_of_words() {
        let read = |word: &str| serde_json::from_str::<CameraProblem>(&format!("\"{word}\""));
        assert_eq!(read("not-found").unwrap(), CameraProblem::NotFound);
        assert_eq!(read("in-use").unwrap(), CameraProblem::InUse);
        assert_eq!(read("access-denied").unwrap(), CameraProblem::AccessDenied);
        assert_eq!(read("unavailable").unwrap(), CameraProblem::Unavailable);
        assert!(read("NotReadableError").is_err());
    }
}
