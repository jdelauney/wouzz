// Une exécution de `ffmpeg` qui encode, suivie jusqu'au bout : avancement annoncé, fichier de travail
// caché, arrêt sur demande. Sert à l'export simple comme à chacune des deux passes.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::export_error::ExportError;
use super::ffmpeg_process::{FfmpegProcess, drain_lines};
use crate::features::captions::infrastructure::file_flags::set_hidden;
use crate::features::export::domain::ffmpeg_arguments::{
    parse_duration_us, parse_out_time_us, percent_of,
};

/// Temps laissé à `ffmpeg` pour obéir à `q` avant d'être arrêté d'office.
const QUIT_GRACE: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(50);

/// Ce qu'on lance.
pub(super) struct Run<'a> {
    pub arguments: Vec<OsString>,
    /// Le dossier de travail du programme ; `None` : celui de Wouzz.
    pub folder: Option<&'a Path>,
    /// Le fichier qu'il écrit, caché dès qu'il existe ; `None` s'il n'en garde aucun.
    pub work_file: Option<&'a Path>,
}

/// Comment il a fini.
pub(super) struct Finished {
    pub status: io::Result<ExitStatus>,
    /// La durée de la source annoncée par `ffmpeg` ; 0 : inconnue.
    pub duration_us: i64,
}

/// `progress` reçoit l'avancement de cette exécution (0 à 99), sans jamais reculer.
pub(super) fn run_ffmpeg(
    ffmpeg: &Path,
    run: &Run,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u8),
) -> Result<Finished, ExportError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(ExportError::Cancelled);
    }
    let mut process =
        FfmpegProcess::spawn_in(ffmpeg, &run.arguments, run.folder).map_err(|error| {
            eprintln!("export : lancement de ffmpeg : {error}");
            ExportError::Failed
        })?;
    let clock = Arc::new(Clock::default());
    let readers = clock.follow(&mut process);
    let status = supervise(&mut process, &clock, run.work_file, cancel, progress);
    // Avant d'attendre les lecteurs : plus aucun programme ne doit tenir les sorties.
    drop(process);
    for reader in readers {
        let _ = reader.join();
    }
    // Arrêté par `q`, `ffmpeg` finit avec le code 0 : c'est Wouzz qui sait qu'il a été annulé.
    if cancel.load(Ordering::Relaxed) {
        return Err(ExportError::Cancelled);
    }
    Ok(Finished {
        status,
        duration_us: clock.duration.load(Ordering::Relaxed),
    })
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
    work_file: Option<&Path>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u8),
) -> io::Result<ExitStatus> {
    let mut to_hide = work_file;
    let mut quit_asked: Option<Instant> = None;
    let mut announced = 0;
    loop {
        if let Some(status) = process.try_finished()? {
            return Ok(status);
        }
        if cancel.load(Ordering::Relaxed) {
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
            progress(percent);
        }
        // `ffmpeg` ne sait pas écraser un fichier déjà caché : on le cache une fois qu'il l'a créé.
        if let Some(path) = to_hide.filter(|path| path.exists()) {
            set_hidden(path, true);
            to_hide = None;
        }
        thread::sleep(TICK);
    }
}
