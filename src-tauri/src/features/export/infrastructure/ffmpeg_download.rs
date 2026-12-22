// L'outil d'export quand le PC n'en a pas : l'archive officielle de FFmpeg, figée dans le code, lue en
// HTTPS une seule fois. L'ordre ne change jamais : fichier partiel, taille bornée, empreinte contrôlée
// (`ModelDownloader`, le téléchargement contrôlé de US-012), PUIS extraction, contrôle de l'outil, et
// enfin mise en place par renommage dans `%LOCALAPPDATA%\Wouzz\ffmpeg\`. Tout se passe dans un dossier
// de travail neuf, effacé à la sortie : un arrêt à n'importe quelle étape ne laisse aucun `ffmpeg`
// incomplet à reprendre.

use std::fs;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use super::ffmpeg_archive::official_source;
pub use super::ffmpeg_archive::{ArchiveSpec, SOURCES_URL};
use super::ffmpeg_locator::{LOCAL_FOLDER_NAME, PROGRAM_NAME, is_usable};
use crate::features::captions::infrastructure::model_download::{
    DownloadError, ModelDownloader, ModelSource,
};
use crate::features::captions::local_data_folder;

/// La licence GPL reste à côté du programme.
const LICENSE_NAME: &str = "LICENSE";
const WORK_FOLDER_NAME: &str = "ffmpeg-download";
const EXTRACTED_FOLDER_NAME: &str = "extracted";
/// Le premier lancement d'un programme neuf peut être long : l'antivirus l'examine en entier.
const FIRST_CHECK_LIMIT: Duration = Duration::from_secs(60);
const TICK: Duration = Duration::from_millis(50);
/// Un antivirus peut tenir un fichier neuf quelques secondes : on réessaie pendant 10 s.
const ATTEMPTS: u32 = 20;
const ATTEMPT_WAIT: Duration = Duration::from_millis(500);

/// Où en est l'installation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallStep {
    /// Pourcentage de l'archive reçue (0 à 100).
    Downloading(u8),
    /// L'archive est conforme : extraction, contrôle et mise en place.
    Installing,
}

/// Ce qui empêche d'installer l'outil. Rien n'est gardé dans aucun cas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallError {
    Download(DownloadError),
    /// L'archive est la bonne mais l'outil n'a pas pu être extrait, lancé ou mis en place.
    Unusable,
}

impl InstallError {
    pub const CANCELLED: Self = Self::Download(DownloadError::Cancelled);

    /// Le mot que reçoit la fenêtre : elle y associe son texte français.
    pub fn code(self) -> &'static str {
        match self {
            Self::Download(error) => error.code(),
            Self::Unusable => "install",
        }
    }
}

/// Télécharge l'outil d'export et le pose dans le dossier de Wouzz.
pub struct FfmpegInstaller {
    source: Arc<dyn ModelSource>,
    archive: ArchiveSpec,
    data_folder: PathBuf,
}

impl FfmpegInstaller {
    /// `data_folder` : le dossier de données de Wouzz, qui reçoit `ffmpeg\`.
    pub fn new(source: Arc<dyn ModelSource>, archive: ArchiveSpec, data_folder: PathBuf) -> Self {
        Self {
            source,
            archive,
            data_folder,
        }
    }

    pub fn for_app() -> Self {
        Self::new(
            Arc::new(official_source()),
            ArchiveSpec::official(),
            local_data_folder(),
        )
    }

    /// La taille annoncée au créateur avant le téléchargement, en Mo.
    pub fn size_megabytes(&self) -> u64 {
        self.downloader(PathBuf::new()).size_megabytes()
    }

    /// Rend le programme mis en place. `cancel` arrête à toute étape.
    pub fn install(
        &self,
        cancel: &AtomicBool,
        step: &mut dyn FnMut(InstallStep),
    ) -> Result<PathBuf, InstallError> {
        let work = WorkFolder::create(self.data_folder.join(WORK_FOLDER_NAME))?;
        let downloader = self.downloader(work.0.clone());
        downloader
            .ensure(cancel, &mut |percent| {
                step(InstallStep::Downloading(percent))
            })
            .map_err(InstallError::Download)?;
        step(InstallStep::Installing);
        let extracted = work.0.join(EXTRACTED_FOLDER_NAME);
        fs::create_dir(&extracted).map_err(|error| unusable("dossier d'extraction", &error))?;
        self.extract(&downloader.model_path(), &extracted, cancel)?;
        let (program, license) = self.extracted_files(&extracted)?;
        let is_usable = is_usable(&program, FIRST_CHECK_LIMIT, cancel);
        // D'abord l'abandon : un contrôle interrompu ne dit rien de l'outil.
        if cancel.load(Ordering::Relaxed) {
            return Err(InstallError::CANCELLED);
        }
        if !is_usable {
            return Err(unusable("contrôle de l'outil", &"refusé"));
        }
        self.place(&program, &license)
    }

    fn downloader(&self, folder: PathBuf) -> ModelDownloader {
        ModelDownloader::new(Arc::clone(&self.source), self.archive.file.clone(), folder)
    }

    /// Le `tar.exe` de Windows, désigné par son chemin absolu, ne sort que les deux fichiers nommés.
    fn extract(
        &self,
        archive: &Path,
        into: &Path,
        cancel: &AtomicBool,
    ) -> Result<(), InstallError> {
        let system = system_folder().ok_or_else(|| unusable("dossier système", &"introuvable"))?;
        let mut tar = Command::new(system.join("tar.exe"))
            .arg("-xf")
            .arg(archive)
            .arg("-C")
            .arg(into)
            .arg(&self.archive.program_entry)
            .arg(&self.archive.license_entry)
            .current_dir(&system)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|error| unusable("lancement de tar", &error))?;
        loop {
            match tar.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(None) if !cancel.load(Ordering::Relaxed) => thread::sleep(TICK),
                Ok(None) => {
                    let _ = tar.kill();
                    let _ = tar.wait();
                    return Err(InstallError::CANCELLED);
                }
                status => return Err(unusable("extraction", &format!("{status:?}"))),
            }
        }
    }

    /// (programme, licence), seulement si l'extraction n'a produit que ces deux fichiers ordinaires.
    fn extracted_files(&self, folder: &Path) -> Result<(PathBuf, PathBuf), InstallError> {
        let inside = |entry: &str| {
            entry
                .split('/')
                .fold(folder.to_path_buf(), |path, part| path.join(part))
        };
        let program = inside(&self.archive.program_entry);
        let license = inside(&self.archive.license_entry);
        let found = files_below(folder).map_err(|error| unusable("contenu extrait", &error))?;
        let is_expected = found.len() == 2 && found.contains(&program) && found.contains(&license);
        if !is_expected {
            return Err(unusable("contenu extrait", &"fichiers inattendus"));
        }
        Ok((program, license))
    }

    /// La licence d'abord : `ffmpeg.exe` n'apparaît qu'entier, et jamais sans elle.
    fn place(&self, program: &Path, license: &Path) -> Result<PathBuf, InstallError> {
        let folder = self.data_folder.join(LOCAL_FOLDER_NAME);
        fs::create_dir_all(&folder).map_err(|error| unusable("dossier de l'outil", &error))?;
        // Le contenu est sur le disque avant que le programme prenne sa place (coupure de courant).
        fs::OpenOptions::new()
            .write(true)
            .open(program)
            .and_then(|file| file.sync_all())
            .map_err(|error| unusable("écriture du programme", &error))?;
        move_over(license, &folder.join(LICENSE_NAME))?;
        let target = folder.join(PROGRAM_NAME);
        move_over(program, &target)?;
        Ok(target)
    }
}

/// Un dossier de travail neuf, effacé avec tout son contenu quand il sort de portée.
struct WorkFolder(PathBuf);

impl WorkFolder {
    fn create(path: PathBuf) -> Result<Self, InstallError> {
        let disk = |_| InstallError::Download(DownloadError::Disk);
        remove_folder(&path).map_err(disk)?;
        fs::create_dir_all(&path).map_err(disk)?;
        Ok(Self(path))
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        if remove_folder(&self.0).is_err() {
            log_failure("dossier de travail non effacé");
        }
    }
}

/// Efface le dossier et son contenu ; un dossier absent n'est pas une erreur.
fn remove_folder(folder: &Path) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match fs::remove_dir_all(folder) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(_) if attempt < ATTEMPTS => thread::sleep(ATTEMPT_WAIT),
            done => return done,
        }
        attempt += 1;
    }
}

/// Tout ce qui n'est pas un dossier sous `folder` ; un lien ou un raccourci de dossier est refusé.
fn files_below(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            files.extend(files_below(&entry.path())?);
        } else if kind.is_file() {
            files.push(entry.path());
        } else {
            return Err(io::Error::other("lien dans l'archive"));
        }
    }
    Ok(files)
}

fn move_over(from: &Path, to: &Path) -> Result<(), InstallError> {
    let mut attempt = 1;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(_) if attempt < ATTEMPTS => thread::sleep(ATTEMPT_WAIT),
            Err(error) => return Err(unusable("mise en place", &error)),
        }
        attempt += 1;
    }
}

/// `C:\Windows\System32`, demandé à Windows plutôt qu'à une variable d'environnement.
fn system_folder() -> Option<PathBuf> {
    let mut buffer = [0u16; 260];
    // SAFETY : le tampon est passé avec sa taille et vit pendant l'appel.
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    (length > 0 && length < buffer.len())
        .then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..length])))
}

/// Efface, sur un fil à part, le dossier de travail qu'un arrêt de Wouzz aurait laissé. À appeler au
/// lancement : aucun téléchargement n'est alors en cours.
pub fn clean_leftover_download_in_background() {
    let spawned = thread::Builder::new()
        .name("nettoyage-ffmpeg".to_string())
        .spawn(|| {
            if remove_folder(&local_data_folder().join(WORK_FOLDER_NAME)).is_err() {
                log_failure("dossier de travail non effacé");
            }
        });
    if let Err(error) = spawned {
        log_failure(&format!("nettoyage impossible : {error}"));
    }
}

fn unusable(step: &str, reason: &dyn std::fmt::Display) -> InstallError {
    log_failure(&format!("{step} : {reason}"));
    InstallError::Unusable
}

/// Seule la raison technique va au journal ; la fenêtre affiche son propre message.
fn log_failure(reason: &str) {
    eprintln!("outil d'export : {reason}");
}
