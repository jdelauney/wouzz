// L'encodeur MP4 de `windows-capture`, partagé entre le fil des images et le fil de la voix : sa
// création (H.264 + AAC mono 48 kHz si la vidéo a une voix) et l'adaptateur qui lui donne la voix.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use windows_capture::encoder::{
    AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoEncoderError,
    VideoSettingsBuilder, VideoSettingsSubType,
};

use crate::features::recording::domain::av_clock::VOICE_SAMPLE_RATE;
use crate::features::recording::domain::video_format::{BITRATE, FRAME_RATE, VideoSize};
use crate::features::recording::{AudioSink, MicrophoneError};

/// Débit de la voix : 96 kbit/s en AAC mono (valeur acceptée par l'encodeur AAC de Windows).
const VOICE_BITRATE: u32 = 96_000;

/// L'encodeur, partagé entre le fil des images et le fil de la voix ; `None` une fois clos.
/// Chaque envoi est un simple dépôt dans une file : le verrou est tenu un instant, donc l'image
/// n'attend jamais le son (le calcul lourd, la réduction de l'image, se fait avant le verrou).
pub type SharedEncoder = Arc<Mutex<Option<VideoEncoder>>>;

pub fn lock_encoder(encoder: &SharedEncoder) -> MutexGuard<'_, Option<VideoEncoder>> {
    encoder.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reçoit la voix déjà placée sur l'horloge commune et la donne à l'encodeur.
pub struct EncoderSink {
    pub encoder: SharedEncoder,
}

impl AudioSink for EncoderSink {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        let bytes: Vec<u8> = samples
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        let mut guard = lock_encoder(&self.encoder);
        let encoder = guard.as_mut().ok_or(MicrophoneError::Write)?;
        // L'encodeur date ce paquet par le nombre d'échantillons déjà reçus : `VoiceFeed` a
        // recalé le flux sur l'horloge commune, donc ce compte EST la position réelle.
        encoder.send_audio_buffer(&bytes, 0).map_err(|error| {
            log_failure(&error.to_string());
            MicrophoneError::Write
        })
    }
}

/// Crée l'encodeur, avec la piste de voix si `with_voice` ; sans voix, la piste est désactivée.
pub fn create_encoder(
    file: &Path,
    size: VideoSize,
    with_voice: bool,
) -> Result<VideoEncoder, VideoEncoderError> {
    let video = VideoSettingsBuilder::new(size.width, size.height)
        .sub_type(VideoSettingsSubType::H264)
        .bitrate(BITRATE)
        .frame_rate(FRAME_RATE);
    let audio = AudioSettingsBuilder::default()
        .channel_count(1)
        .sample_rate(VOICE_SAMPLE_RATE)
        .bit_per_sample(16)
        .bitrate(VOICE_BITRATE)
        .disabled(!with_voice);
    VideoEncoder::new(video, audio, ContainerSettingsBuilder::default(), file)
}

/// Seule la raison technique va au journal ; le créateur reçoit un message en français ailleurs.
fn log_failure(reason: &str) {
    eprintln!("encodage de la vidéo : {reason}");
}
