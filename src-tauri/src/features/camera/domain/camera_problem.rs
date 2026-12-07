// Les raisons pour lesquelles la webcam ne s'allume pas, et la règle « la bulle est-elle visible ? ».
// Ni l'une ni l'autre ne dépend de Windows ni de Tauri.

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

/// La bulle est visible quand la case est cochée ET que les effets sont actifs. Effets coupés, la
/// case reste cochée mais la fenêtre est détruite (la webcam s'éteint) ; elle revient avec les effets.
pub fn is_bubble_shown(is_checked: bool, effects_active: bool) -> bool {
    is_checked && effects_active
}

#[cfg(test)]
mod tests {
    use super::{CameraProblem, is_bubble_shown};

    #[test]
    fn bubble_is_shown_only_when_checked_and_effects_active() {
        assert!(is_bubble_shown(true, true));
        assert!(!is_bubble_shown(true, false));
        assert!(!is_bubble_shown(false, true));
        assert!(!is_bubble_shown(false, false));
    }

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
