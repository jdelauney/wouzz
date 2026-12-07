// Fait passer la voix du micro vers l'encodeur : chaque paquet est placé sur l'horloge commune
// (`AvClock`) avant d'être écrit, avec du silence pour un trou. Le micro et l'encodeur sont des
// ports : les tests branchent des doublures, Windows branche WASAPI et l'encodeur MP4.
// Si le micro disparaît en cours de route (casque débranché), la piste son reçoit du silence jusqu'à
// l'arrêt : l'encodeur attend des données sur chaque piste ouverte, l'image ne doit jamais l'attendre.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::domain::av_clock::{
    Alignment, AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE, duration_ticks,
};
use super::{AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead, VoiceLossKind};

/// L'horloge partagée entre le fil de la voix et le fil des images (qui fixe l'origine).
pub type SharedClock = Arc<Mutex<AvClock>>;

/// Pas du silence de remplacement : assez court pour que l'encodeur ne manque jamais de son.
const SILENCE_STEP: Duration = Duration::from_millis(20);
/// Silence écrit d'un coup : 20 ms, pour ne jamais allouer un grand tableau.
const SILENCE_CHUNK_FRAMES: usize = VOICE_SAMPLE_RATE as usize / 50;
/// Le même silence, en échantillons entrelacés.
const SILENCE_CHUNK_SAMPLES: usize = SILENCE_CHUNK_FRAMES * VOICE_CHANNELS;
/// Silence inséré au plus pour un paquet (2 s) : au-delà, le son rattrape son retard peu à peu.
const MAX_SILENCE_PER_PACKET: i64 = 2 * TICKS_PER_SECOND;
/// Attente de l'encodeur par tranches, pour voir l'arrêt ou la perte de la voix.
const SINK_POLL: Duration = Duration::from_millis(100);
/// Pas d'attente avant de revoir si l'horloge a son origine (voix muette).
const ORIGIN_POLL: Duration = Duration::from_millis(5);

/// « La voix ne va plus à la vidéo », avec sa raison : posé par le fil de la voix quand le micro
/// disparaît, ou par la capture quand l'encodeur refuse la piste. Les copies partagent la même case.
#[derive(Clone, Default)]
pub struct VoiceLoss(Arc<Mutex<Option<VoiceLossKind>>>);

impl VoiceLoss {
    /// Garde la première raison posée : une voix déjà indisponible ne devient pas « disparue ».
    pub fn mark(&self, kind: VoiceLossKind) {
        let mut reason = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        reason.get_or_insert(kind);
    }

    pub fn kind(&self) -> Option<VoiceLossKind> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_lost(&self) -> bool {
        self.kind().is_some()
    }
}

/// Attend l'encodeur que la capture dépose sur le port. Rend `None` si rien ne viendra : arrêt
/// demandé, voix refusée par l'encodeur (`loss` posé), ou port fermé.
pub fn wait_for_sink(
    sinks: &Receiver<Box<dyn AudioSink>>,
    stop: &AtomicBool,
    loss: &VoiceLoss,
) -> Option<Box<dyn AudioSink>> {
    loop {
        match sinks.recv_timeout(SINK_POLL) {
            Ok(sink) => return Some(sink),
            Err(RecvTimeoutError::Timeout) if !stop.load(Ordering::Acquire) && !loss.is_lost() => {}
            Err(_) => return None,
        }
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
                Ok(MicrophoneRead::Packet(packet)) => self.feed(&packet, true)?,
                Ok(MicrophoneRead::DoubtfulTime(packet)) => self.feed(&packet, false)?,
                Ok(MicrophoneRead::Idle) => {}
                Ok(MicrophoneRead::Ended) => break,
                Err(_) => return self.continue_in_silence(stop),
            }
        }
        Ok(())
    }

    /// Écrit le silence du trou éventuel, puis ce qui reste du paquet une fois recalé.
    /// `stamp_known` : l'heure du paquet est-elle sûre ?
    fn feed(&mut self, packet: &AudioPacket, stamp_known: bool) -> Result<(), MicrophoneError> {
        let alignment = {
            let mut clock = self.lock_clock();
            let frames = packet.samples.len() / VOICE_CHANNELS;
            match placement_qpc(&clock, packet.qpc_start, stamp_known) {
                Some(qpc) => clock.align_on_timeline(qpc, frames),
                None => Alignment::dropped(frames),
            }
        };
        self.write_silence(alignment.silence_frames)?;
        let kept = &packet.samples[alignment.skip_frames * VOICE_CHANNELS..];
        if kept.is_empty() {
            return Ok(());
        }
        self.sink.write(kept)
    }

    /// Le micro a disparu : la voix est marquée « disparue », puis la piste son continue en silence
    /// jusqu'à l'arrêt, pour que la vidéo reste complète et synchronisée.
    fn continue_in_silence(&mut self, stop: &AtomicBool) -> Result<(), MicrophoneError> {
        self.loss.mark(VoiceLossKind::Disappeared);
        self.write_silence_on_clock(stop)
    }

    /// Voix muette (« Enregistrer sans voix » avec le son du PC) : attend l'origine de l'horloge, puis
    /// écrit le silence au rythme de l'horloge jusqu'à `stop`, sans jamais marquer de perte.
    pub fn run_silent(&mut self, stop: &AtomicBool) -> Result<(), MicrophoneError> {
        self.wait_for_origin(stop);
        self.write_silence_on_clock(stop)
    }

    /// Écrit le silence au rythme de l'horloge (et non d'un compte d'échantillons) jusqu'à `stop`.
    /// Le temps d'une pause ne compte pas : la voix n'avance pas plus que l'image.
    fn write_silence_on_clock(&mut self, stop: &AtomicBool) -> Result<(), MicrophoneError> {
        let mut wanted = self.lock_clock().audio_position();
        let mut last = Instant::now();
        while !stop.load(Ordering::Acquire) {
            thread::sleep(SILENCE_STEP);
            let now = Instant::now();
            if !self.lock_clock().is_paused() {
                wanted += duration_ticks(now - last);
            }
            last = now;
            let frames = self.lock_clock().fill_silence_to(wanted);
            self.write_silence(frames)?;
        }
        Ok(())
    }

    /// Rend la main dès que l'horloge a son origine (la première image), ou à l'arrêt.
    fn wait_for_origin(&self, stop: &AtomicBool) {
        while !stop.load(Ordering::Acquire) && self.lock_clock().origin().is_none() {
            thread::sleep(ORIGIN_POLL);
        }
    }

    /// Écrit `frames` trames de silence (sur tous les canaux), par tranches de 20 ms.
    fn write_silence(&mut self, mut frames: u64) -> Result<(), MicrophoneError> {
        let silence = [0i16; SILENCE_CHUNK_SAMPLES];
        while frames > 0 {
            let chunk = frames.min(SILENCE_CHUNK_FRAMES as u64) as usize;
            self.sink.write(&silence[..chunk * VOICE_CHANNELS])?;
            frames -= chunk as u64;
        }
        Ok(())
    }

    fn lock_clock(&self) -> MutexGuard<'_, AvClock> {
        self.clock.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Date (100 ns, ligne de temps sans pauses) à donner à `align_on_timeline`. Heure douteuse : le
/// compte courant, donc ni trou ni recalage. Trou au-delà de `MAX_SILENCE_PER_PACKET` : date ramenée
/// à ce trou maximal. `None` : le paquet est écarté (sans origine, il précède la première image ; ou il
/// tombe dans une pause).
fn placement_qpc(clock: &AvClock, packet_qpc: i64, stamp_known: bool) -> Option<i64> {
    let now = clock.current_qpc()?;
    if !stamp_known {
        return (!clock.is_paused()).then_some(now);
    }
    let timeline = clock.timeline_qpc(packet_qpc)?;
    Some(timeline.min(now + MAX_SILENCE_PER_PACKET))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ce que le sink a reçu : les échantillons, et la plus grande écriture d'un coup.
    #[derive(Default)]
    struct Spy {
        samples: Vec<i16>,
        largest_write: usize,
    }

    struct SpySink(Arc<Mutex<Spy>>);

    impl AudioSink for SpySink {
        fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
            let mut spy = self.0.lock().expect("espion");
            spy.largest_write = spy.largest_write.max(samples.len());
            spy.samples.extend_from_slice(samples);
            Ok(())
        }
    }

    /// Une voix d'origine `origin` ; les paquets de « voix » valent 1, le silence vaut 0.
    fn feed_from(origin: i64) -> (VoiceFeed, Arc<Mutex<Spy>>) {
        let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
        clock.set_origin(origin);
        let spy = Arc::new(Mutex::new(Spy::default()));
        let sink = SpySink(Arc::clone(&spy));
        let feed = VoiceFeed::new(Arc::new(Mutex::new(clock)), Box::new(sink));
        (feed, spy)
    }

    fn packet(qpc_start: i64, frames: usize) -> AudioPacket {
        AudioPacket {
            qpc_start,
            samples: vec![1; frames * VOICE_CHANNELS],
        }
    }

    #[test]
    fn doubtful_timestamp_is_placed_right_after_the_sound_written() {
        let (mut feed, spy) = feed_from(0);
        feed.feed(&packet(0, 480), true).expect("premier paquet");
        // Une heure absurde : le paquet suit le son déjà écrit, sans trou ni recalage.
        feed.feed(&packet(i64::MAX / 2, 480), false)
            .expect("paquet à l'heure douteuse");
        let spy = spy.lock().expect("espion");
        assert_eq!(spy.samples.len(), 960 * VOICE_CHANNELS);
        assert!(spy.samples.iter().all(|&sample| sample == 1));
    }

    #[test]
    fn the_first_loss_reason_is_kept() {
        let loss = VoiceLoss::default();
        loss.mark(VoiceLossKind::Unavailable);
        loss.mark(VoiceLossKind::Disappeared);
        assert_eq!(loss.kind(), Some(VoiceLossKind::Unavailable));
    }

    #[test]
    fn hole_is_capped_per_packet_and_written_in_small_chunks() {
        let (mut feed, spy) = feed_from(0);
        feed.feed(&packet(0, 480), true).expect("premier paquet");
        // Trou de 10 s : 2 s de silence au plus pour ce paquet, écrits par tranches de 20 ms.
        feed.feed(&packet(10 * TICKS_PER_SECOND, 480), true)
            .expect("paquet après un long trou");
        let spy = spy.lock().expect("espion");
        let silence = spy.samples.iter().filter(|&&sample| sample == 0).count();
        assert_eq!(silence, 2 * VOICE_SAMPLE_RATE as usize * VOICE_CHANNELS);
        assert_eq!(
            spy.samples.len(),
            480 * VOICE_CHANNELS + silence + 480 * VOICE_CHANNELS
        );
        assert!(spy.largest_write <= SILENCE_CHUNK_SAMPLES);
    }

    #[test]
    fn silent_voice_writes_silence_on_the_clock_without_marking_a_loss() {
        let (mut feed, spy) = feed_from(0);
        let stop = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(100));
                stop.store(true, Ordering::Release);
            });
            feed.run_silent(&stop).expect("voix muette");
        });
        assert!(!feed.loss.is_lost());
        let spy = spy.lock().expect("espion");
        assert!(spy.samples.iter().all(|&sample| sample == 0));
        // Calé sur l'horloge : au moins 50 ms de silence après 100 ms d'attente.
        assert!(feed.lock_clock().audio_position() >= TICKS_PER_SECOND / 20);
    }
}
