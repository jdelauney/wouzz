// Exporte une vidéo : `ffmpeg` la lit et écrit un fichier de travail caché `.<nom>.part`, renommé à la
// fin sans rien écraser. Annulé ou en échec, l'export efface son fichier de travail : aucun fichier à
// moitié écrit, et l'original n'est jamais ouvert en écriture.
//
// Le travail est long : l'appelant le lance sur un fil à part.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub use super::export_error::ExportError;
use super::export_error::FailureSigns;
use super::ffmpeg_process::{FfmpegProcess, drain_lines};
use super::output_check::is_whole;
use crate::features::captions::infrastructure::file_flags::set_hidden;
use crate::features::export::domain::export_choice::ExportSource;
use crate::features::export::domain::export_name::ExportName;
use crate::features::export::domain::export_profile::ExportProfile;
use crate::features::export::domain::ffmpeg_arguments::{
    export_arguments, parse_duration_us, parse_out_time_us, percent_of,
};
use crate::features::recording::DiskSpace;
use crate::features::recording::finish::MoveRefused;
use crate::features::recording::infrastructure::disk_space::VolumeDiskSpace;
use crate::features::recording::infrastructure::system_context::videos_folder;
use crate::features::recording::infrastructure::video_folder::wouzz_folder;
use crate::features::recording::infrastructure::video_move::move_without_replacing;

/// Le renommage final peut buter sur un antivirus ou un indexeur qui regarde le fichier neuf.
const RENAME_ATTEMPTS: u32 = 20;
const RENAME_WAIT: Duration = Duration::from_millis(500);
/// Un `ffmpeg` qu'on vient d'arrêter relâche son fichier avec un léger retard.
const REMOVE_ATTEMPTS: u32 = 50;
const REMOVE_WAIT: Duration = Duration::from_millis(100);
/// Temps laissé à `ffmpeg` pour obéir à `q` avant d'être arrêté d'office.
const QUIT_GRACE: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(50);

/// Le fichier à lire selon le choix, contrôlé au moment de partir : la version sous-titrée a pu être
/// supprimée pendant que la fenêtre de choix était ouverte.
pub fn source_file(
    source: ExportSource,
    original: PathBuf,
    subtitled: Option<PathBuf>,
) -> Result<PathBuf, ExportError> {
    let (file, missing) = match source {
        ExportSource::Original => (Some(original), ExportError::VideoNotFound),
        ExportSource::Subtitled => (subtitled, ExportError::SubtitledNotFound),
    };
    file.filter(|path| path.is_file()).ok_or(missing)
}

/// Ce qu'on donne à l'export : de quoi demander l'arrêt, et où dire l'avancement (0 à 99).
pub struct ExportControl {
    pub cancel: Arc<AtomicBool>,
    pub progress: Box<dyn FnMut(u8) + Send>,
}

impl ExportControl {
    /// Sans suivi ni arrêt : pour un appelant qui n'en a pas besoin.
    pub fn none() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            progress: Box::new(|_| {}),
        }
    }
}

/// Le fichier de travail : effacé quand il sort de portée, sauf s'il a pris son nom final.
struct WorkFile(PathBuf);

impl Drop for WorkFile {
    fn drop(&mut self) {
        for _ in 0..REMOVE_ATTEMPTS {
            match fs::remove_file(&self.0) {
                Ok(()) => return,
                // Publié, ou jamais créé : rien à effacer.
                Err(error) if error.kind() == io::ErrorKind::NotFound => return,
                Err(_) => thread::sleep(REMOVE_WAIT),
            }
        }
        log_failure("fichier de travail restant non effacé");
    }
}

/// Crée `<nom> (<profil>).mp4` à côté de `video` avec ce `ffmpeg`. Rend le fichier créé.
pub fn export_video(
    ffmpeg: &Path,
    video: &Path,
    profile: &ExportProfile,
    control: ExportControl,
) -> Result<PathBuf, ExportError> {
    let (target, part) = target_and_part(video, profile).ok_or(ExportError::VideoNotFound)?;
    let work_file = WorkFile(part);
    let cancel = Arc::clone(&control.cancel);
    encode(ffmpeg, video, profile, &work_file.0, control)?;
    publish(&work_file.0, &target, &cancel)?;
    Ok(target)
}

/// Le nom libre de l'export et son fichier de travail ; `None` si la vidéo n'est plus là.
fn target_and_part(video: &Path, profile: &ExportProfile) -> Option<(PathBuf, PathBuf)> {
    if !video.is_file() {
        return None;
    }
    let folder = video.parent()?;
    let stem = video.file_stem()?.to_string_lossy();
    let is_taken = |name: &str| {
        folder.join(name).exists() || folder.join(ExportName::part_name(name)).exists()
    };
    let name = ExportName::free_name(&stem, profile, &is_taken);
    Some((
        folder.join(&name),
        folder.join(ExportName::part_name(&name)),
    ))
}

fn encode(
    ffmpeg: &Path,
    video: &Path,
    profile: &ExportProfile,
    part: &Path,
    control: ExportControl,
) -> Result<(), ExportError> {
    let cancel = Arc::clone(&control.cancel);
    if cancel.load(Ordering::Relaxed) {
        return Err(ExportError::Cancelled);
    }
    let arguments = export_arguments(profile, video, part);
    let mut process = FfmpegProcess::spawn(ffmpeg, &arguments).map_err(|error| {
        log_failure(&format!("lancement de ffmpeg : {error}"));
        ExportError::Failed
    })?;
    let clock = Arc::new(Clock::default());
    let readers = clock.follow(&mut process);
    let status = supervise(&mut process, &clock, part, control);
    // Avant d'attendre les lecteurs : plus aucun programme ne doit tenir les sorties.
    drop(process);
    for reader in readers {
        let _ = reader.join();
    }
    // Arrêté par `q`, `ffmpeg` finit avec le code 0 : c'est Wouzz qui sait qu'il a été annulé.
    if cancel.load(Ordering::Relaxed) {
        return Err(ExportError::Cancelled);
    }
    // Le code 0 ne suffit pas : le fichier est relu avant d'être publié.
    let has_succeeded = status.as_ref().is_ok_and(ExitStatus::success);
    if has_succeeded
        && is_whole(
            ffmpeg,
            part,
            clock.duration.load(Ordering::Relaxed),
            &cancel,
        )
    {
        return Ok(());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(ExportError::Cancelled);
    }
    log_failure(&format!("export refusé, ffmpeg : {status:?}"));
    let exit_code = status.ok().and_then(|status| status.code());
    Err(failure_signs(exit_code.filter(|code| *code != 0), video).diagnosis())
}

/// Relevés tant que le fichier de travail est là : l'effacer libère de la place.
fn failure_signs(exit_code: Option<i32>, video: &Path) -> FailureSigns {
    let folder = video.parent();
    FailureSigns {
        exit_code,
        free_bytes: folder.and_then(|folder| VolumeDiskSpace.free_bytes(folder)),
        has_source: video.is_file(),
        can_write: folder.is_none_or(can_create_file),
    }
}

/// Essaie de créer un fichier dans le dossier, puis l'efface.
fn can_create_file(folder: &Path) -> bool {
    let probe = folder.join(format!(".wouzz-ecriture-{}.tmp", std::process::id()));
    match fs::File::create_new(&probe) {
        Ok(file) => {
            drop(file);
            if fs::remove_file(&probe).is_err() {
                log_failure("fichier d'essai d'écriture non effacé");
            }
            true
        }
        Err(error) => error.kind() == io::ErrorKind::AlreadyExists,
    }
}

/// La durée de la vidéo et l'instant déjà écrit, en microsecondes, tels que `ffmpeg` les annonce.
#[derive(Default)]
struct Clock {
    duration: AtomicI64,
    written: AtomicI64,
}

impl Clock {
    /// Vide les deux sorties de `ffmpeg` en continu, en retenant la durée et l'avancement.
    fn follow(self: &Arc<Self>, process: &mut FfmpegProcess) -> [JoinHandle<()>; 2] {
        let (output, errors) = process.take_output();
        let (progress, header) = (Arc::clone(self), Arc::clone(self));
        [
            drain_lines(output, move |line| {
                if let Some(time) = parse_out_time_us(line) {
                    progress.written.store(time, Ordering::Relaxed);
                }
            }),
            drain_lines(errors, move |line| {
                if let Some(duration) = parse_duration_us(line) {
                    header.duration.store(duration, Ordering::Relaxed);
                }
            }),
        ]
    }

    fn percent(&self) -> u8 {
        percent_of(
            self.written.load(Ordering::Relaxed),
            self.duration.load(Ordering::Relaxed),
        )
    }
}

/// Attend la fin de `ffmpeg` : annonce l'avancement, cache le fichier de travail dès qu'il existe, et
/// arrête le programme quand l'annulation est demandée.
fn supervise(
    process: &mut FfmpegProcess,
    clock: &Clock,
    part: &Path,
    mut control: ExportControl,
) -> io::Result<ExitStatus> {
    let mut is_hidden = false;
    let mut quit_asked: Option<Instant> = None;
    let mut announced = 0;
    loop {
        if let Some(status) = process.try_finished()? {
            return Ok(status);
        }
        if control.cancel.load(Ordering::Relaxed) {
            match quit_asked {
                None => {
                    process.request_quit();
                    quit_asked = Some(Instant::now());
                }
                Some(asked) if asked.elapsed() > QUIT_GRACE => process.kill(),
                Some(_) => {}
            }
        }
        let percent = clock.percent();
        if percent > announced {
            announced = percent;
            (control.progress)(percent);
        }
        // `ffmpeg` ne sait pas écraser un fichier déjà caché : on le cache une fois qu'il l'a créé.
        if !is_hidden && part.exists() {
            set_hidden(part, true);
            is_hidden = true;
        }
        thread::sleep(TICK);
    }
}

/// Le fichier de travail prend son nom, sans écraser personne.
fn publish(part: &Path, target: &Path, cancel: &AtomicBool) -> Result<(), ExportError> {
    set_hidden(part, false);
    for attempt in 1..=RENAME_ATTEMPTS {
        // Annulé pendant l'attente (fenêtre fermée avec accord) : aucun fichier ne doit rester.
        if cancel.load(Ordering::Relaxed) {
            return Err(ExportError::Cancelled);
        }
        match move_without_replacing(part, target) {
            Ok(()) => return Ok(()),
            Err(MoveRefused::InUse) if attempt < RENAME_ATTEMPTS => thread::sleep(RENAME_WAIT),
            Err(_) => break,
        }
    }
    log_failure("renommage du fichier de travail impossible");
    Err(ExportError::CannotWrite)
}

/// Efface les fichiers de travail qu'un export interrompu (Wouzz quitté) a laissés dans ce dossier.
pub fn clean_leftover_exports(videos_folder: &Path) {
    let Ok(entries) = fs::read_dir(videos_folder) else {
        return;
    };
    for entry in entries.flatten() {
        let is_part = entry.file_name().to_str().is_some_and(ExportName::is_part);
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_part && is_file && fs::remove_file(entry.path()).is_err() {
            log_failure("fichier de travail restant non effacé");
        }
    }
}

/// Au lancement : nettoie le dossier habituel et celui choisi dans les Réglages, sur un fil à part (un
/// lecteur réseau injoignable ne doit pas geler le lancement).
pub fn clean_leftover_exports_in_background(chosen_folder: Option<PathBuf>) {
    let spawned = thread::Builder::new()
        .name("nettoyage-exports".to_string())
        .spawn(move || {
            let usual = videos_folder().map(|root| wouzz_folder(&root));
            for folder in usual.iter().chain(chosen_folder.iter()) {
                clean_leftover_exports(folder);
            }
        });
    if let Err(error) = spawned {
        log_failure(&format!("nettoyage impossible : {error}"));
    }
}

/// Seule la raison technique va au journal ; le créateur reçoit `ExportError::message`.
fn log_failure(reason: &str) {
    eprintln!("export : {reason}");
}
