// La piste son d'une vidéo, prête pour la transcription : lue par Media Foundation (PCM 16 bits stéréo
// 48 kHz, comme l'enregistrement l'écrit), puis passée en mono 16 kHz par la même conversion que la
// copie de la voix prise pendant l'enregistrement (`VoiceDownsampler`, testée en US-012). Sert aux
// vidéos qui n'ont pas de `.srt` : seul le son est décodé, jamais l'image. La vidéo est lue seulement.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::video_reader::{Decoded, VideoReader};
use super::voice_copy::VoiceDownsampler;

/// Ce qui empêche de lire le son. Le détail va au journal, jamais au créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundError {
    /// La vidéo ne se lit pas.
    Unreadable,
    /// Le créateur a annulé pendant la lecture.
    Cancelled,
}

/// Le son de la vidéo en 16 kHz mono, flottants entre -1 et 1 (le format de whisper). Une vidéo sans
/// piste son donne une liste vide.
pub fn read_voice(video: &Path, cancel: &AtomicBool) -> Result<Vec<f32>, SoundError> {
    let mut reader = VideoReader::open_sound_only(video).map_err(|error| {
        eprintln!("son de la vidéo : lecture impossible ({})", error.0);
        SoundError::Unreadable
    })?;
    if !reader.has_sound() {
        return Ok(Vec::new());
    }
    let mut downsampler = VoiceDownsampler::default();
    let mut converted = Vec::new();
    while let Some(decoded) = reader.read_next().map_err(|error| {
        eprintln!("son de la vidéo : lecture interrompue ({})", error.0);
        SoundError::Unreadable
    })? {
        if cancel.load(Ordering::Relaxed) {
            return Err(SoundError::Cancelled);
        }
        if let Decoded::Sound(bytes) = decoded {
            push_pcm(&bytes, &mut downsampler, &mut converted);
        }
    }
    Ok(converted
        .into_iter()
        .map(|sample| f32::from(sample) / 32_768.0)
        .collect())
}

/// Ajoute des octets PCM 16 bits little-endian (stéréo entrelacé) à la conversion en cours.
fn push_pcm(bytes: &[u8], downsampler: &mut VoiceDownsampler, out: &mut Vec<i16>) {
    let stereo: Vec<i16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| i16::from_le_bytes(pair))
        .collect();
    downsampler.push(&stereo, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_second_of_stereo_48k_gives_16000_mono_samples() {
        let bytes: Vec<u8> = (0..96_000).flat_map(|_| 3_000i16.to_le_bytes()).collect();
        let (mut downsampler, mut out) = (VoiceDownsampler::default(), Vec::new());

        push_pcm(&bytes, &mut downsampler, &mut out);

        assert_eq!(out.len(), 16_000);
        assert!(out.iter().all(|&sample| sample == 3_000));
    }
}
