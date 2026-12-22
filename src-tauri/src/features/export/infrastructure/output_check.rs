// Contrôle ce que `ffmpeg` a fait avant de publier : un code de sortie 0 ne prouve pas que le fichier est
// entier. Il est relu paquet par paquet (`ffprobe` n'est pas téléchargé), sous Job Object ; la même
// lecture mesure la source d'un export limité en poids. Un échec est diagnostiqué ici.

use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::encode_run::Finished;
use super::export_error::{ExportError, FailureSigns};
use super::ffmpeg_process::run_reading;
use crate::features::export::domain::ffmpeg_arguments::{PacketEnd, is_complete, packet_arguments};
use crate::features::recording::DiskSpace;
use crate::features::recording::infrastructure::disk_space::VolumeDiskSpace;

/// La relecture dure selon la vidéo et le disque : on ne borne que son silence.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);

/// Les paquets de `file` ; `None` s'il ne se lit pas jusqu'au bout. `cancel` arrête la lecture.
pub(super) fn read_packets(ffmpeg: &Path, file: &Path, cancel: &AtomicBool) -> Option<PacketEnd> {
    let packets = Arc::new(Mutex::new(PacketEnd::default()));
    let lines = Arc::new(AtomicU64::new(0));
    let (sink, count) = (Arc::clone(&packets), Arc::clone(&lines));
    let read = move |line: &str| {
        sink.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .read(line);
        count.fetch_add(1, Ordering::Relaxed);
    };
    let (mut seen, mut heard) = (0, Instant::now());
    let keeps_waiting = || {
        let now = lines.load(Ordering::Relaxed);
        if now != seen {
            (seen, heard) = (now, Instant::now());
        }
        !cancel.load(Ordering::Relaxed) && heard.elapsed() < SILENCE_LIMIT
    };
    let status = run_reading(ffmpeg, &packet_arguments(file), read, keeps_waiting);
    let packets = std::mem::take(&mut *packets.lock().unwrap_or_else(PoisonError::into_inner));
    status
        .is_some_and(|status| status.success())
        .then_some(packets)
}

/// Vrai si `file` se lit et va au bout des `source_duration_us` de la source (0 : durée inconnue).
fn is_whole(ffmpeg: &Path, file: &Path, source_duration_us: i64, cancel: &AtomicBool) -> bool {
    read_packets(ffmpeg, file, cancel)
        .is_some_and(|packets| is_complete(packets.end_us(), source_duration_us))
}

/// Le fichier `part` d'un encodage fini est-il publiable ? Le code 0 ne suffit pas : il est relu.
pub(super) fn check_output(
    ffmpeg: &Path,
    video: &Path,
    part: &Path,
    finished: Finished,
    cancel: &AtomicBool,
) -> Result<(), ExportError> {
    let has_succeeded = finished.status.as_ref().is_ok_and(ExitStatus::success);
    if has_succeeded && is_whole(ffmpeg, part, finished.duration_us, cancel) {
        return Ok(());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(ExportError::Cancelled);
    }
    Err(diagnose(video, finished.status))
}

/// La raison d'un échec, sur les signes relevés tant que le fichier de travail est là : l'effacer
/// libère de la place.
pub(super) fn diagnose(video: &Path, status: io::Result<ExitStatus>) -> ExportError {
    eprintln!("export : export refusé, ffmpeg : {status:?}");
    let folder = video.parent();
    let exit_code = status.ok().and_then(|status| status.code());
    let signs = FailureSigns {
        exit_code: exit_code.filter(|code| *code != 0),
        free_bytes: folder.and_then(|folder| VolumeDiskSpace.free_bytes(folder)),
        has_source: video.is_file(),
        can_write: folder.is_none_or(can_create_file),
    };
    signs.diagnosis()
}

/// Essaie de créer un fichier dans le dossier, puis l'efface.
fn can_create_file(folder: &Path) -> bool {
    let probe = folder.join(format!(".wouzz-ecriture-{}.tmp", std::process::id()));
    match fs::File::create_new(&probe) {
        Ok(file) => {
            drop(file);
            if fs::remove_file(&probe).is_err() {
                eprintln!("export : fichier d'essai d'écriture non effacé");
            }
            true
        }
        Err(error) => error.kind() == io::ErrorKind::AlreadyExists,
    }
}
