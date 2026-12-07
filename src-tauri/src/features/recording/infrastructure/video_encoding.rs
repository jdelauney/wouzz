// L'encodeur MP4 de `windows-capture`, partagé entre le fil des images et le fil de la voix : sa
// création (H.264 + AAC stéréo 48 kHz si la vidéo a une voix) et l'adaptateur qui lui donne la voix.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use windows_capture::encoder::{
    AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoEncoderError,
    VideoSettingsBuilder, VideoSettingsSubType,
};

use crate::features::recording::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use crate::features::recording::domain::video_format::{BITRATE, FRAME_RATE, VideoSize};
use crate::features::recording::{AudioSink, MicrophoneError};

/// Débit de la voix : 96 kbit/s en AAC stéréo (valeur acceptée par l'encodeur AAC de Windows).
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
        // L'encodeur date ce paquet par le nombre de trames déjà reçues : `VoiceFeed` a
        // recalé le flux sur l'horloge commune, donc ce compte EST la position réelle.
        encoder.send_audio_buffer(&bytes, 0).map_err(|error| {
            log_failure(&error.to_string());
            MicrophoneError::Write
        })
    }
}

/// Une seule création d'encodeur à la fois dans le processus : plusieurs créations ensemble ont donné
/// `MF_E_TRANSFORM_TYPE_NOT_SET` (`0xC00D6D60`, échec intermittent des tests et de la version sous-titrée).
/// Cause supposée, non démontrée (voir `media_session.rs`) ; ce verrou est la protection principale.
static CREATION: Mutex<()> = Mutex::new(());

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
        .channel_count(VOICE_CHANNELS as u32)
        .sample_rate(VOICE_SAMPLE_RATE)
        .bit_per_sample(16)
        .bitrate(VOICE_BITRATE)
        .disabled(!with_voice);
    let _creation = CREATION.lock().unwrap_or_else(PoisonError::into_inner);
    VideoEncoder::new(video, audio, ContainerSettingsBuilder::default(), file)
}

/// Seule la raison technique va au journal ; le créateur reçoit un message en français ailleurs.
fn log_failure(reason: &str) {
    eprintln!("encodage de la vidéo : {reason}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const WIDTH: u32 = 320;
    const HEIGHT: u32 = 240;
    /// Une demi-seconde d'images (30 i/s) et de son : de quoi remplir les deux pistes.
    const FRAMES: i64 = 15;

    /// Canaux de la piste `mp4a` : l'entrée audio MP4 les donne 20 octets après son type
    /// (réservés 6 + index 2 + réservés 8).
    fn aac_channel_count(mp4: &[u8]) -> Option<u16> {
        let at = mp4.windows(4).position(|tag| tag == b"mp4a")? + 4 + 16;
        Some(u16::from_be_bytes([*mp4.get(at)?, *mp4.get(at + 1)?]))
    }

    #[test]
    fn voice_track_is_stereo_aac() {
        let folder = std::env::temp_dir().join(format!("wouzz-stereo-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("dossier temporaire");
        let file = folder.join("stereo.mp4");
        let size = VideoSize {
            width: WIDTH,
            height: HEIGHT,
        };
        let encoder = create_encoder(&file, size, true).expect("encodeur");
        let shared: SharedEncoder = Arc::new(Mutex::new(Some(encoder)));
        let mut sink = EncoderSink {
            encoder: Arc::clone(&shared),
        };
        let image = vec![128u8; (WIDTH * HEIGHT * 4) as usize];
        // 20 ms de son stéréo entrelacé par image : 960 trames, donc 1 920 échantillons.
        let sound = vec![1_000i16; 960 * VOICE_CHANNELS];
        for index in 0..FRAMES {
            let mut guard = lock_encoder(&shared);
            let encoder = guard.as_mut().expect("encodeur ouvert");
            encoder
                .send_frame_buffer(&image, index * 333_333)
                .expect("image");
            drop(guard);
            sink.write(&sound).expect("son");
        }
        let encoder = lock_encoder(&shared).take().expect("encodeur ouvert");
        encoder.finish().expect("vidéo finalisée");

        let bytes = fs::read(&file).expect("vidéo lue");
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(aac_channel_count(&bytes), Some(2));
    }
}
