// Entre la voix et l'encodeur : mélange à la voix, trame par trame, le son du PC pris à la même
// place sur la ligne de temps. La voix arrive déjà calée sur l'horloge commune par `VoiceFeed`
// (silence pour un trou) ; sa position dans le flux EST l'instant dans la vidéo.
// La voix est retenue 50 ms avant d'être écrite : le son du PC, capté sur son propre fil, a ainsi le
// temps d'arriver. Rien n'attend jamais un paquet manquant : sans son du PC, c'est du silence.

use super::domain::audio_mix::{AudioMix, SharedTrack, lock_track};
use super::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use super::{AudioSink, MicrophoneError};

/// Voix retenue avant écriture : 50 ms, en échantillons entrelacés.
const HOLD_SAMPLES: usize = VOICE_SAMPLE_RATE as usize / 20 * VOICE_CHANNELS;

pub struct MixingSink {
    inner: Box<dyn AudioSink>,
    system: SharedTrack,
    mix: AudioMix,
    /// La voix reçue et pas encore écrite (les 50 ms de retenue).
    held: Vec<i16>,
}

impl MixingSink {
    pub fn new(inner: Box<dyn AudioSink>, system: SharedTrack) -> Self {
        Self {
            inner,
            system,
            mix: AudioMix::default(),
            held: Vec::new(),
        }
    }

    /// Mélange ce bloc de voix avec la même durée de son du PC, puis l'écrit.
    fn emit(&mut self, voice: &[i16]) -> Result<(), MicrophoneError> {
        let system = lock_track(&self.system).take(voice.len() / VOICE_CHANNELS);
        let mixed = self.mix.mix(voice, &system);
        self.inner.write(&mixed)
    }
}

impl AudioSink for MixingSink {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        self.held.extend_from_slice(samples);
        let ready = self.held.len().saturating_sub(HOLD_SAMPLES);
        let ready = ready - ready % VOICE_CHANNELS;
        if ready == 0 {
            return Ok(());
        }
        let block: Vec<i16> = self.held.drain(..ready).collect();
        self.emit(&block)
    }
}

impl Drop for MixingSink {
    /// À l'arrêt, la voix retenue part avec la fin de la vidéo.
    fn drop(&mut self) {
        let rest = std::mem::take(&mut self.held);
        if !rest.is_empty() {
            let _ = self.emit(&rest);
        }
    }
}
