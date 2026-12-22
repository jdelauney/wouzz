// Télécharger un fichier attendu une seule fois : le modèle de transcription, et l'archive de l'outil
// d'export (`export/infrastructure/ffmpeg_download.rs`). Les seuls accès réseau de Wouzz : des lectures
// de fichiers publics, qui n'envoient aucune donnée du créateur. Rien n'est gardé tant que le fichier
// n'est pas complet ET que son empreinte SHA-256 n'est pas la bonne : écriture dans un fichier
// temporaire du même dossier, puis remplacement d'un coup ; sinon le temporaire est effacé.
// `ModelSource` est le port de la lecture ; `WinHttpSource` est son adaptateur (WinHTTP de Windows).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::sha256::Sha256;
use super::winhttp_source::WinHttpSource;
use crate::features::captions::{MODEL_FILE_NAME, models_folder};

/// Taille exacte du modèle (octets), fixée dans le code : un fichier tronqué ou rallongé est refusé.
pub const MODEL_SIZE: u64 = 190_085_487;
/// Empreinte SHA-256 du modèle, fixée dans le code : un fichier substitué est refusé.
pub const MODEL_SHA256: &str = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";
/// Un mégaoctet tel qu'on l'annonce au créateur.
const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const TEMP_EXTENSION: &str = "part";

/// Ce qui peut empêcher la lecture du modèle, vu de la source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceError {
    /// Pas de connexion (mode Avion, serveur injoignable).
    Offline,
    /// La connexion s'est coupée en cours de route.
    Interrupted,
    /// Le serveur a répondu, mais sans le fichier.
    Unavailable,
}

/// D'où vient le modèle. `fetch` remet chaque bloc reçu à `sink`, qui répond `false` pour arrêter.
pub trait ModelSource: Send + Sync {
    fn fetch(&self, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), SourceError>;
}

/// Ce que le créateur doit apprendre d'un téléchargement raté. Rien n'est gardé dans aucun cas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadError {
    Offline,
    Interrupted,
    Unavailable,
    /// Fichier complet mais pas celui attendu (taille ou empreinte fausse), ou non vérifiable.
    Corrupted,
    /// Le créateur a annulé.
    Cancelled,
    /// Écriture impossible (disque plein, dossier refusé).
    Disk,
}

impl DownloadError {
    /// Le mot que reçoit la fenêtre : elle y associe son texte français.
    pub fn code(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Interrupted => "interrupted",
            Self::Unavailable => "unavailable",
            Self::Corrupted => "corrupted",
            Self::Cancelled => "cancelled",
            Self::Disk => "disk",
        }
    }
}

impl From<SourceError> for DownloadError {
    fn from(error: SourceError) -> Self {
        match error {
            SourceError::Offline => Self::Offline,
            SourceError::Interrupted => Self::Interrupted,
            SourceError::Unavailable => Self::Unavailable,
        }
    }
}

/// Ce que `ensure` a fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadOutcome {
    /// Le modèle était déjà là : rien n'a été téléchargé.
    AlreadyPresent,
    Downloaded,
}

/// Le fichier attendu : son nom, sa taille et son empreinte.
#[derive(Debug, Clone)]
pub struct ModelSpec {
    pub file_name: String,
    pub size: u64,
    pub sha256: String,
}

impl ModelSpec {
    pub fn official() -> Self {
        Self {
            file_name: MODEL_FILE_NAME.to_string(),
            size: MODEL_SIZE,
            sha256: MODEL_SHA256.to_string(),
        }
    }
}

/// Garde le modèle sur le PC : le télécharge s'il manque, le vérifie, le pose.
pub struct ModelDownloader {
    source: Arc<dyn ModelSource>,
    spec: ModelSpec,
    folder: PathBuf,
}

impl ModelDownloader {
    pub fn new(source: Arc<dyn ModelSource>, spec: ModelSpec, folder: PathBuf) -> Self {
        Self {
            source,
            spec,
            folder,
        }
    }

    /// Le téléchargeur de Wouzz : Hugging Face, le modèle officiel, `%LOCALAPPDATA%\Wouzz\models\`.
    pub fn for_app() -> Self {
        Self::new(
            Arc::new(WinHttpSource::official()),
            ModelSpec::official(),
            models_folder(),
        )
    }

    pub fn model_path(&self) -> PathBuf {
        self.folder.join(&self.spec.file_name)
    }

    /// Présent et de la bonne taille. L'empreinte n'est vérifiée qu'au téléchargement : relire
    /// 190 Mo à chaque coche coûterait des secondes sur un disque lent.
    pub fn is_present(&self) -> bool {
        fs::metadata(self.model_path())
            .is_ok_and(|meta| meta.is_file() && meta.len() == self.spec.size)
    }

    /// La taille annoncée au créateur avant le téléchargement, en Mo.
    pub fn size_megabytes(&self) -> u64 {
        self.spec.size.div_ceil(BYTES_PER_MEGABYTE)
    }

    /// Télécharge le modèle s'il manque. `progress` reçoit 0 à 100 ; `cancel` arrête le téléchargement.
    pub fn ensure(
        &self,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(u8),
    ) -> Result<DownloadOutcome, DownloadError> {
        if self.is_present() {
            return Ok(DownloadOutcome::AlreadyPresent);
        }
        fs::create_dir_all(&self.folder).map_err(|_| DownloadError::Disk)?;
        let temp = temp_of(&self.model_path());
        let placed = self
            .download_to(&temp, cancel, progress)
            .and_then(|()| fs::rename(&temp, self.model_path()).map_err(|_| DownloadError::Disk));
        if placed.is_err() {
            let _ = fs::remove_file(&temp);
        }
        placed.map(|()| DownloadOutcome::Downloaded)
    }

    /// Écrit le fichier reçu dans `temp`, puis le vérifie (taille, empreinte).
    fn download_to(
        &self,
        temp: &Path,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(u8),
    ) -> Result<(), DownloadError> {
        let mut receiver = Receiver {
            file: File::create(temp).map_err(|_| DownloadError::Disk)?,
            hasher: Sha256::new().map_err(|_| DownloadError::Corrupted)?,
            received: 0,
            expected: self.spec.size,
            last_percent: 0,
            cancel,
            progress,
            failure: None,
        };
        let fetched = self.source.fetch(&mut |chunk| receiver.accept(chunk));
        if let Some(failure) = receiver.failure {
            return Err(failure);
        }
        fetched.map_err(DownloadError::from)?;
        self.verify(receiver, cancel)
    }

    /// Contrôle final du fichier reçu : taille, puis empreinte, puis annulation. Un échec ne garde rien.
    fn verify(&self, receiver: Receiver<'_>, cancel: &AtomicBool) -> Result<(), DownloadError> {
        if receiver.received != self.spec.size {
            return Err(DownloadError::Interrupted);
        }
        receiver.file.sync_all().map_err(|_| DownloadError::Disk)?;
        let fingerprint = receiver
            .hasher
            .finish_hex()
            .map_err(|_| DownloadError::Corrupted)?;
        if !fingerprint.eq_ignore_ascii_case(&self.spec.sha256) {
            return Err(DownloadError::Corrupted);
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(DownloadError::Cancelled);
        }
        Ok(())
    }
}

/// Le fichier temporaire d'un téléchargement : à côté du modèle, extension `.bin.part`.
fn temp_of(model: &Path) -> PathBuf {
    model.with_extension(format!("bin.{TEMP_EXTENSION}"))
}

/// Efface le `.part` que laisse un arrêt brutal de Wouzz pendant un téléchargement. À appeler au
/// lancement, avant tout téléchargement : aucun n'est alors en cours.
pub fn delete_leftover_part(folder: &Path) {
    let temp = temp_of(&folder.join(MODEL_FILE_NAME));
    if let Err(error) = fs::remove_file(&temp)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("sous-titres : téléchargement du modèle restant non effacé");
    }
}

/// Reçoit les blocs : les écrit, les compte, les passe à l'empreinte et dit l'avancement.
struct Receiver<'a> {
    file: File,
    hasher: Sha256,
    received: u64,
    expected: u64,
    last_percent: u8,
    cancel: &'a AtomicBool,
    progress: &'a mut dyn FnMut(u8),
    /// La raison de l'arrêt, quand c'est le récepteur qui a arrêté la lecture.
    failure: Option<DownloadError>,
}

impl Receiver<'_> {
    /// `false` arrête la lecture (annulation, écriture impossible, fichier plus gros que prévu).
    fn accept(&mut self, chunk: &[u8]) -> bool {
        if self.cancel.load(Ordering::Relaxed) {
            return self.stop(DownloadError::Cancelled);
        }
        if self.file.write_all(chunk).is_err() {
            return self.stop(DownloadError::Disk);
        }
        if self.hasher.update(chunk).is_err() {
            return self.stop(DownloadError::Corrupted);
        }
        self.received += chunk.len() as u64;
        if self.received > self.expected {
            return self.stop(DownloadError::Corrupted);
        }
        self.report_progress();
        true
    }

    fn stop(&mut self, failure: DownloadError) -> bool {
        self.failure = Some(failure);
        false
    }

    /// N'annonce que les changements : la fenêtre n'est pas inondée de messages identiques.
    fn report_progress(&mut self) {
        let percent = (self.received * 100 / self.expected.max(1)) as u8;
        if percent != self.last_percent {
            self.last_percent = percent;
            (self.progress)(percent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leftover_part_is_deleted_at_launch() {
        let folder = std::env::temp_dir().join(format!("wouzz-test-part-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("dossier de test");
        let part = temp_of(&folder.join(MODEL_FILE_NAME));
        fs::write(&part, b"partiel").expect("fichier partiel");

        delete_leftover_part(&folder);

        assert!(!part.exists());
        let _ = fs::remove_dir_all(&folder);
    }
}
