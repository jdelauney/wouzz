// Les réponses des commandes de l'éditeur des sous-titres (US-033), envoyées à la page en JSON (`status`
// au format kebab-case). Elles ne donnent que l'issue, jamais de détail technique. `videoPath` : la vidéo
// telle que l'éditeur la tient après l'action, qui a pu être renommée pendant la correction.

use serde::Serialize;

use crate::features::captions::domain::caption_edit::PhraseProblem;
use crate::features::captions::editing_session::PhraseView;

/// Un texte refusé, tel que la page le reçoit : le rang de la phrase et la raison (mot d'une liste fermée).
#[derive(Serialize)]
pub struct ProblemView {
    index: usize,
    reason: &'static str,
}

pub fn problem_view(problem: PhraseProblem) -> ProblemView {
    ProblemView {
        index: problem.index,
        reason: problem.problem.code(),
    }
}

/// Ce que donne « Enregistrer ».
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum SaveOutcome {
    /// Écrit ; les phrases qui restent (les phrases vidées sont retirées).
    Saved {
        phrases: Vec<PhraseView>,
        #[serde(rename = "videoPath")]
        video_path: String,
    },
    /// Des textes ne respectent pas les règles ; rien n'est écrit.
    Invalid { problems: Vec<ProblemView> },
    /// Le `.srt` n'a pas pu être remplacé (ouvert ailleurs, disque plein) : il est intact.
    WriteFailed,
}

/// Ce que donne « Remplacer ».
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum ReplaceOutcome {
    /// Textes à afficher, phrases corrigées, rang des phrases laissées (trop longues). Rien n'est écrit.
    Replaced {
        texts: Vec<String>,
        replaced: usize,
        skipped: Vec<usize>,
    },
    NothingFound,
    /// Le texte cherché ou de remplacement ne convient pas (mot d'une liste fermée).
    Rejected {
        reason: &'static str,
    },
}

/// Ce que donne « Revenir au texte d'origine ».
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum RevertOutcome {
    /// Phrases de la transcription de départ ; rien n'est écrit avant « Enregistrer ».
    Reverted {
        phrases: Vec<PhraseView>,
        #[serde(rename = "videoPath")]
        video_path: String,
    },
    OriginUnreadable,
}
