// Fait passer la voix du micro vers l'encodeur : chaque paquet est placé sur l'horloge commune
// (`AvClock`) avant d'être écrit, avec du silence pour un trou. Le micro et l'encodeur sont des
// ports : les tests branchent des doublures, Windows branche WASAPI et l'encodeur MP4.
// Si le micro disparaît en cours de route (casque débranché), la piste son reçoit du silence jusqu'à
// l'arrêt : l'encodeur attend des données sur chaque piste ouverte, l'image ne doit jamais l'attendre.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::domain::av_clock::{AvClock, duration_ticks};
use super::{AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead};

/// L'horloge partagée entre le fil de la voix et le fil des images (qui fixe l'origine).
pub type SharedClock = Arc<Mutex<AvClock>>;

/// Pas du silence de remplacement : assez court pour que l'encodeur ne manque jamais de son.
const SILENCE_STEP: Duration = Duration::from_millis(20);

/// « Le micro a disparu » : posé par le fil de la voix, lu par la surveillance qui prévient le
/// créateur. Les copies partagent le même drapeau.
#[derive(Clone, Default)]
pub struct VoiceLoss(Arc<AtomicBool>);

impl VoiceLoss {
    pub fn mark(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_lost(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub struct VoiceFeed {
    clock: SharedClock,
    sink: Box<dyn AudioSink>,
    loss: VoiceLoss,
}

impl VoiceFeed {
    pub fn new(clock: SharedClock, sink: Box<dyn AudioSink>) -> Self {
        Self {
            clock,
            sink,
            loss: VoiceLoss::default(),
        }
    }

    /// Partage ce drapeau avec l'appelant : il passe à « perdu » quand le micro disparaît.
    pub fn with_loss(mut self, loss: VoiceLoss) -> Self {
        self.loss = loss;
        self
    }

    /// Lit le micro jusqu'à `stop` ou à la fin du flux. Rend la main régulièrement (le micro rend
    /// « rien pour l'instant ») pour que `stop` soit vu vite. Une erreur de lecture, c'est le micro
    /// qui disparaît : la suite est du silence jusqu'à `stop`. Seul l'encodeur qui refuse le son
    /// est une erreur.
    pub fn run(
        &mut self,
        microphone: &mut dyn Microphone,
        stop: &AtomicBool,
    ) -> Result<(), MicrophoneError> {
        while !stop.load(Ordering::Acquire) {
            match microphone.read() {
                Ok(MicrophoneRead::Packet(packet)) => self.feed(&packet)?,
                Ok(MicrophoneRead::Idle) => {}
                Ok(MicrophoneRead::Ended) => break,
                Err(_) => return self.continue_in_silence(stop),
            }
        }
        Ok(())
    }

    /// Écrit le silence du trou éventuel, puis ce qui reste du paquet une fois recalé.
    fn feed(&mut self, packet: &AudioPacket) -> Result<(), MicrophoneError> {
        let alignment = self
            .lock_clock()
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

    /// Le micro a disparu : la piste son continue, muette, au rythme de l'horloge (et non d'un
    /// compte d'échantillons) jusqu'à l'arrêt, pour que la vidéo reste complète et synchronisée.
    fn continue_in_silence(&mut self, stop: &AtomicBool) -> Result<(), MicrophoneError> {
        self.loss.mark();
        let lost_at = Instant::now();
        let base = self.lock_clock().audio_position();
        while !stop.load(Ordering::Acquire) {
            thread::sleep(SILENCE_STEP);
            let wanted = base + duration_ticks(lost_at.elapsed());
            let frames = self.lock_clock().fill_silence_to(wanted);
            if frames > 0 {
                self.sink.write(&vec![0i16; frames as usize])?;
            }
        }
        Ok(())
    }

    fn lock_clock(&self) -> MutexGuard<'_, AvClock> {
        self.clock.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
