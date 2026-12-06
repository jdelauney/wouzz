// La fin d'un enregistrement vue du créateur : les vidéos qui attendent dans une fenêtre de fin, et
// ce qu'on peut en faire (les lire, les retrouver dans le dossier). Rien ici ne dépend de Tauri :
// le dossier des vidéos est un trait (`VideoFolder`), l'adaptateur Windows est dans
// `infrastructure/finish_window.rs` et les tests le remplacent par un dossier temporaire.
//
// Le cœur connaît la vidéo qu'il vient de créer : la fenêtre ne donne jamais de chemin, seulement
// son numéro. Une vidéo supprimée ou déplacée depuis l'arrêt est constatée à chaque action.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use super::domain::finished_video::{FinishedVideo, VideoState};
use super::domain::video_rename::{NameRefusal, VideoName};

/// Le dossier des vidéos, tel qu'on le dit au créateur (jamais le chemin complet du système).
const FOLDER_LABEL: &str = "Vidéos\\Wouzz";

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

/// Ce que Windows fait pour nous : dire si un fichier existe, l'ouvrir avec le programme par défaut,
/// l'afficher dans l'Explorateur. L'adaptateur est `SystemVideoFolder`, les tests utilisent une doublure.
pub trait VideoFolder: Send + Sync {
    fn exists(&self, path: &Path) -> bool;
    /// Ouvre un fichier (lecteur par défaut) ou un dossier (Explorateur).
    fn open(&self, path: &Path) -> Result<(), OpenRefused>;
    /// Ouvre l'Explorateur sur le dossier du fichier, le fichier sélectionné.
    fn reveal(&self, path: &Path) -> Result<(), OpenRefused>;
    /// Renomme un fichier, et ÉCHOUE si la cible existe déjà (jamais d'écrasement, ni de contrôle
    /// « existe ? » séparé : le contrôle et le renommage sont une seule opération du système).
    fn move_without_replacing(&self, from: &Path, to: &Path) -> Result<(), MoveRefused>;
}

/// Pourquoi une action sur la vidéo n'a pas eu lieu. Le message est fait pour le créateur : en
/// français, sans chemin du système ni erreur brute.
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
            Self::Unknown => "Cette fenêtre ne correspond plus à une vidéo.".to_string(),
            Self::NotReady => "La vidéo se finalise encore : patientez un instant.".to_string(),
            Self::Missing(name) => format!(
                "« {name} » est introuvable dans {FOLDER_LABEL} : elle a été déplacée ou supprimée."
            ),
            Self::Refused(action) => (*action).to_string(),
        }
    }
}

/// Pourquoi un renommage n'a pas eu lieu ; la vidéo garde alors son ancien nom.
#[derive(Debug, PartialEq, Eq)]
pub enum RenameError {
    /// La vidéo elle-même est inaccessible (inconnue, en finalisation, introuvable).
    Video(VideoAccessError),
    /// Le nom tapé est refusé par les règles du nom.
    Name(NameRefusal),
    /// Une autre vidéo porte déjà ce nom (casse ignorée) ; porte le nom du fichier visé.
    Taken(String),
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
            Self::Taken(file_name) => {
                format!("« {file_name} » existe déjà dans {FOLDER_LABEL}. Choisissez un autre nom.")
            }
            Self::InUse => {
                "La vidéo est ouverte dans un autre programme : fermez-la, puis renommez-la."
                    .to_string()
            }
            Self::Refused => "Windows n'a pas pu renommer la vidéo.".to_string(),
        }
    }
}

/// Ce que la fenêtre de fin affiche d'une vidéo.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoView {
    /// Le nom sans extension (`2026-12-06 14-32`).
    pub name: String,
    /// Le nom avec l'extension (`2026-12-06 14-32.mp4`).
    pub file_name: String,
    /// La durée lisible (« 4 min 12 s »).
    pub duration: String,
    pub state: VideoState,
}

/// Les vidéos des fenêtres de fin ouvertes, par numéro (une fenêtre par vidéo).
#[derive(Default)]
pub struct FinishDesk {
    videos: Mutex<HashMap<u32, FinishedVideo>>,
    next_id: Mutex<u32>,
}

impl FinishDesk {
    /// Range une vidéo en finalisation et rend son numéro.
    pub fn register(&self, video: FinishedVideo) -> u32 {
        let mut next = self.next_id.lock().unwrap_or_else(PoisonError::into_inner);
        *next += 1;
        self.videos().insert(*next, video);
        *next
    }

    /// L'encodeur a fermé le fichier : la vidéo est prête.
    pub fn mark_ready(&self, id: u32) {
        if let Some(video) = self.videos().get_mut(&id) {
            video.mark_ready();
        }
    }

    /// La fenêtre est fermée (ou la vidéo n'a pas pu être finalisée) : on l'oublie.
    pub fn forget(&self, id: u32) {
        self.videos().remove(&id);
    }

    pub fn is_known(&self, id: u32) -> bool {
        self.videos().contains_key(&id)
    }

    pub fn is_ready(&self, id: u32) -> bool {
        self.videos()
            .get(&id)
            .is_some_and(|video| video.state() == VideoState::Ready)
    }

    /// Ce que la fenêtre affiche ; « introuvable » si le fichier n'est plus là.
    pub fn view(&self, id: u32, folder: &dyn VideoFolder) -> Option<VideoView> {
        let video = self.videos().get(&id)?.clone();
        let is_missing = video.state() == VideoState::Ready && !folder.exists(video.path());
        let mut view = view_of(&video);
        if is_missing {
            view.state = VideoState::Missing;
        }
        Some(view)
    }

    /// Renomme la vidéo de cette fenêtre. Le nom est revérifié ici (la fenêtre n'est pas crue) ; la cible
    /// est construite dans le dossier de la vidéo, jamais depuis un chemin reçu. Rend la vidéo à
    /// jour. Le verrou reste pris pendant le déplacement : deux renommages ne se croisent pas.
    pub fn rename(
        &self,
        id: u32,
        requested: &str,
        folder: &dyn VideoFolder,
    ) -> Result<VideoView, RenameError> {
        let name = VideoName::parse(requested).map_err(RenameError::Name)?;
        let mut videos = self.videos();
        let video = videos
            .get_mut(&id)
            .ok_or(RenameError::Video(VideoAccessError::Unknown))?;
        if video.state() != VideoState::Ready {
            return Err(RenameError::Video(VideoAccessError::NotReady));
        }
        let target_name = name.file_name();
        if target_name != video.file_name() {
            let from = video.path().to_path_buf();
            let to = from.with_file_name(&target_name);
            if !folder.exists(&from) {
                return Err(RenameError::Video(VideoAccessError::Missing(
                    video.file_name(),
                )));
            }
            folder
                .move_without_replacing(&from, &to)
                .map_err(|refused| rename_error(refused, &target_name, video))?;
            video.move_to(to);
        }
        Ok(view_of(video))
    }

    /// « Ouvrir » : la vidéo se lit dans le lecteur par défaut de Windows.
    pub fn open(&self, id: u32, folder: &dyn VideoFolder) -> Result<(), VideoAccessError> {
        let path = self.readable_path(id, folder)?;
        const REFUSED: &str =
            "Windows n'a pas pu ouvrir la vidéo. Vérifiez qu'un lecteur vidéo est installé.";
        folder
            .open(&path)
            .map_err(|_| VideoAccessError::Refused(REFUSED))
    }

    /// « Afficher dans le dossier » : l'Explorateur s'ouvre sur la vidéo, sélectionnée.
    pub fn reveal(&self, id: u32, folder: &dyn VideoFolder) -> Result<(), VideoAccessError> {
        let path = self.readable_path(id, folder)?;
        const REFUSED: &str = "Windows n'a pas pu afficher le dossier Vidéos\\Wouzz.";
        folder
            .reveal(&path)
            .map_err(|_| VideoAccessError::Refused(REFUSED))
    }

    /// « Ouvrir le dossier Vidéos\Wouzz » : seul recours quand la vidéo a disparu.
    pub fn open_folder(&self, id: u32, folder: &dyn VideoFolder) -> Result<(), VideoAccessError> {
        const REFUSED: &str = "Le dossier Vidéos\\Wouzz est introuvable.";
        let video = self.videos().get(&id).cloned();
        let parent = video
            .as_ref()
            .and_then(|video| video.path().parent())
            .ok_or(VideoAccessError::Unknown)?;
        if !folder.exists(parent) {
            return Err(VideoAccessError::Refused(REFUSED));
        }
        folder
            .open(parent)
            .map_err(|_| VideoAccessError::Refused(REFUSED))
    }

    /// Le fichier de la vidéo, à condition qu'elle soit prête et encore dans le dossier.
    fn readable_path(
        &self,
        id: u32,
        folder: &dyn VideoFolder,
    ) -> Result<PathBuf, VideoAccessError> {
        let video = self
            .videos()
            .get(&id)
            .cloned()
            .ok_or(VideoAccessError::Unknown)?;
        if video.state() != VideoState::Ready {
            return Err(VideoAccessError::NotReady);
        }
        if !folder.exists(video.path()) {
            return Err(VideoAccessError::Missing(video.file_name()));
        }
        Ok(video.path().to_path_buf())
    }

    fn videos(&self) -> MutexGuard<'_, HashMap<u32, FinishedVideo>> {
        self.videos.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn view_of(video: &FinishedVideo) -> VideoView {
    VideoView {
        name: video.name(),
        file_name: video.file_name(),
        duration: video.duration_text(),
        state: video.state(),
    }
}

fn rename_error(refused: MoveRefused, target_name: &str, video: &FinishedVideo) -> RenameError {
    match refused {
        MoveRefused::AlreadyExists => RenameError::Taken(target_name.to_string()),
        MoveRefused::InUse => RenameError::InUse,
        MoveRefused::NotFound => RenameError::Video(VideoAccessError::Missing(video.file_name())),
        MoveRefused::Other => RenameError::Refused,
    }
}
