// Fait passer la voix du micro vers l'encodeur : chaque paquet est placé sur l'horloge commune
// (`AvClock`) avant d'être écrit, avec du silence pour un trou. Le micro et l'encodeur sont des
// ports : les tests branchent des doublures, Windows branche WASAPI et l'encodeur MP4.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::domain::av_clock::AvClock;
use super::{AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead};

/// L'horloge partagée entre le fil de la voix et le fil des images (qui fixe l'origine).
pub type SharedClock = Arc<Mutex<AvClock>>;

pub struct VoiceFeed {
    clock: SharedClock,
    sink: Box<dyn AudioSink>,
}

impl VoiceFeed {
    pub fn new(clock: SharedClock, sink: Box<dyn AudioSink>) -> Self {
        Self { clock, sink }
    }

    /// Lit le micro jusqu'à `stop`, à la fin du flux ou à la première erreur. Rend la main
    /// régulièrement (le micro rend « rien pour l'instant ») pour que `stop` soit vu vite.
    pub fn run(
        &mut self,
        microphone: &mut dyn Microphone,
        stop: &AtomicBool,
    ) -> Result<(), MicrophoneError> {
        while !stop.load(Ordering::Acquire) {
            match microphone.read()? {
                MicrophoneRead::Packet(packet) => self.feed(&packet)?,
                MicrophoneRead::Idle => {}
                MicrophoneRead::Ended => break,
            }
        }
        Ok(())
    }

    /// Écrit le silence du trou éventuel, puis ce qui reste du paquet une fois recalé.
    fn feed(&mut self, packet: &AudioPacket) -> Result<(), MicrophoneError> {
        let alignment = self
            .clock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .align_packet(packet.qpc_start, packet.samples.len());
        if alignment.silence_frames > 0 {
            let silence = vec![0i16; alignment.silence_frames as usize];
            self.sink.write(&silence)?;
        }
        let kept = &packet.samples[alignment.skip_frames..];
        if kept.is_empty() {
            return Ok(());
        }
        self.sink.write(kept)
    }
}
