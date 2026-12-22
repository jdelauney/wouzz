// Contrôle le fichier de travail avant de le publier : un code de sortie 0 ne prouve pas qu'il est
// entier. `ffmpeg` le relit paquet par paquet (`ffprobe` n'est pas téléchargé), sous Job Object.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::ffmpeg_process::run_reading;
use crate::features::export::domain::ffmpeg_arguments::{PacketEnd, is_complete, packet_arguments};

/// La relecture dure selon la vidéo et le disque : on ne borne que son silence.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);

/// Vrai si `file` se lit et va au bout des `source_duration_us` de la source (0 : durée inconnue).
/// `cancel` arrête la relecture : le fichier n'est alors pas retenu.
pub(super) fn is_whole(
    ffmpeg: &Path,
    file: &Path,
    source_duration_us: i64,
    cancel: &AtomicBool,
) -> bool {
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
    let end_us = packets
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .end_us();
    status.is_some_and(|status| status.success()) && is_complete(end_us, source_duration_us)
}
