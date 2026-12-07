// Les refus de la fin d'un enregistrement : ce que Windows refuse (`OpenRefused`, `MoveRefused`) et
// pourquoi une action sur la vidéo n'a pas eu lieu (`VideoAccessError`, `RenameError`). Chaque
// message est fait pour le créateur : en français, sans chemin du système ni erreur brute, avec
// ce qu'il peut faire ensuite.

use super::domain::video_rename::NameRefusal;

/// Le dossier des vidéos, tel qu'on le dit au créateur (jamais le chemin complet du système).
pub(super) const FOLDER_LABEL: &str = "Vidéos\\Wouzz";

/// Windows (ou le dossier d'essai) a refusé l'ouverture ; la raison technique est déjà au journal.
#[derive(Debug, PartialEq, Eq)]
pub struct OpenRefused;

/// Pourquoi le système n'a pas déplacé un fichier ; la raison technique est déjà au journal.
#[derive(Debug, PartialEq, Eq)]
pub enum MoveRefused {
    /// Un fichier porte déjà le nom visé (casse ignorée) : il n'a pas été touché.
    AlreadyExists,
    /// Le fichier est ouvert ailleurs (lecteur vidéo) ou protégé.
    InUse,
    /// Le fichier à renommer n'est plus là.
    NotFound,
    Other,
}

/// Pourquoi une action sur la vidéo n'a pas eu lieu.
#[derive(Debug, PartialEq, Eq)]
pub enum VideoAccessError {
    /// Aucune vidéo pour ce numéro (fenêtre restée ouverte après un redémarrage de Wouzz).
    Unknown,
    /// L'encodeur n'a pas fini : la vidéo n'est pas encore lisible.
    NotReady,
    /// Le fichier n'est plus dans le dossier ; porte son nom.
    Missing(String),
    /// Windows a refusé ; porte ce qu'il fallait faire.
    Refused(&'static str),
}

impl VideoAccessError {
    pub fn message(&self) -> String {
        match self {
            Self::Unknown => {
                "Cette fenêtre ne correspond plus à une vidéo. Fermez cette fenêtre.".to_string()
            }
            Self::NotReady => "La vidéo se finalise encore : patientez un instant.".to_string(),
            Self::Missing(name) => format!(
                "« {name} » est introuvable dans {FOLDER_LABEL} : elle a été déplacée ou supprimée."
            ),
            Self::Refused(action) => (*action).to_string(),
        }
    }
}

/// Le fichier visé par un renommage refusé parce qu'il existe déjà, et un nom libre à proposer.
#[derive(Debug, PartialEq, Eq)]
pub struct TakenName {
    /// Le nom du fichier déjà pris, extension comprise.
    pub file_name: String,
    /// Un nom libre proche, sans extension (« TCD – épisode 2 ») ; `None` si aucun n'a été trouvé.
    pub suggestion: Option<String>,
}

/// Pourquoi un renommage n'a pas eu lieu ; la vidéo garde alors son ancien nom.
#[derive(Debug, PartialEq, Eq)]
pub enum RenameError {
    /// La vidéo elle-même est inaccessible (inconnue, en finalisation, introuvable).
    Video(VideoAccessError),
    /// Le nom tapé est refusé par les règles du nom.
    Name(NameRefusal),
    /// Une autre vidéo porte déjà ce nom (casse ignorée).
    Taken(TakenName),
    /// Le fichier est ouvert dans un autre programme, ou protégé.
    InUse,
    /// Windows a refusé pour une autre raison.
    Refused,
}

impl RenameError {
    pub fn message(&self) -> String {
        match self {
            Self::Video(error) => error.message(),
            Self::Name(refusal) => refusal.message(),
            Self::Taken(taken) => taken_message(taken),
            Self::InUse => {
                "La vidéo est ouverte dans un autre programme : fermez-la, puis renommez-la."
                    .to_string()
            }
            Self::Refused => {
                "Windows n'a pas pu renommer la vidéo. Réessayez, ou renommez-la depuis l'Explorateur."
                    .to_string()
            }
        }
    }
}

fn taken_message(taken: &TakenName) -> String {
    let file_name = &taken.file_name;
    match &taken.suggestion {
        Some(suggestion) => format!(
            "« {file_name} » existe déjà dans {FOLDER_LABEL}. Essayez par exemple « {suggestion} »."
        ),
        None => {
            format!("« {file_name} » existe déjà dans {FOLDER_LABEL}. Choisissez un autre nom.")
        }
    }
}
