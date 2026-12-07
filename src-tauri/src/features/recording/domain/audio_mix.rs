// Mélange de la voix et du son du PC dans l'unique piste son de la vidéo.
// `AudioMix` fait la somme : le son du PC baisse de moitié quand la voix parle, et la somme est
// limitée en douceur pour ne jamais saturer (grésillement). `SystemTrack` met le son du PC sur la
// même ligne de temps que la voix (`AvClock`) : il rend toujours autant de trames qu'on lui en
// demande, du silence quand la sortie son n'a rien livré (le loopback WASAPI n'envoie aucun paquet
// quand rien ne joue : la voie du son ne l'attend jamais).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::av_clock::{AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE};

/// Au-dessus de ce niveau (≈ -30 dBFS), la voix « parle » et le son du PC baisse.
const SPEAKING_LEVEL: u16 = 1_000;
/// Gain du son du PC quand la voix parle.
const DUCKED_GAIN: f32 = 0.5;
/// La baisse dure encore 300 ms après la dernière trame forte : pas de remontée entre deux mots.
const HOLD_FRAMES: u32 = VOICE_SAMPLE_RATE * 3 / 10;
/// Baisse en 10 ms et remontée en 200 ms : le gain bouge sans claquement.
const DUCK_STEP: f32 = (1.0 - DUCKED_GAIN) / (VOICE_SAMPLE_RATE / 100) as f32;
const RELEASE_STEP: f32 = (1.0 - DUCKED_GAIN) / (VOICE_SAMPLE_RATE / 5) as f32;
/// Début de la compression douce de la somme, et plafond (jamais dépassé : rien ne sature).
const KNEE: f32 = 0.8 * i16::MAX as f32;
const CEILING: f32 = i16::MAX as f32;
/// Son du PC gardé en attente au plus 5 s (si la voie du son ne le consomme plus).
const MAX_QUEUE_FRAMES: usize = 5 * VOICE_SAMPLE_RATE as usize;
/// Trou maximal rattrapé d'un coup par un paquet du son du PC (2 s), comme pour la voix.
const MAX_GAP_TICKS: i64 = 2 * TICKS_PER_SECOND;

pub struct AudioMix {
    gain: f32,
    hold_frames: u32,
}

impl Default for AudioMix {
    fn default() -> Self {
        Self {
            gain: 1.0,
            hold_frames: 0,
        }
    }
}

impl AudioMix {
    /// Mélange `voice` et `system` (même longueur, stéréo entrelacée, même ligne de temps).
    pub fn mix(&mut self, voice: &[i16], system: &[i16]) -> Vec<i16> {
        debug_assert_eq!(voice.len(), system.len());
        let mut mixed = Vec::with_capacity(voice.len());
        let frames = voice
            .as_chunks::<VOICE_CHANNELS>()
            .0
            .iter()
            .zip(system.as_chunks::<VOICE_CHANNELS>().0);
        for (voice_frame, system_frame) in frames {
            self.follow_voice(voice_frame);
            for (&voice_sample, &system_sample) in voice_frame.iter().zip(system_frame) {
                mixed.push(self.add(voice_sample, system_sample));
            }
        }
        mixed
    }

    /// Fait glisser le gain du son du PC vers sa cible, selon que la voix parle ou non.
    fn follow_voice(&mut self, voice_frame: &[i16]) {
        let level = voice_frame.iter().map(|s| s.unsigned_abs()).max();
        if level.is_some_and(|level| level > SPEAKING_LEVEL) {
            self.hold_frames = HOLD_FRAMES;
        } else {
            self.hold_frames = self.hold_frames.saturating_sub(1);
        }
        self.gain = if self.hold_frames > 0 {
            (self.gain - DUCK_STEP).max(DUCKED_GAIN)
        } else {
            (self.gain + RELEASE_STEP).min(1.0)
        };
    }

    /// Voix seule (aucun son du PC) : intacte ; sinon somme limitée.
    fn add(&self, voice: i16, system: i16) -> i16 {
        if system == 0 {
            return voice;
        }
        let sum = f32::from(voice) + f32::from(system) * self.gain;
        soft_limit(sum).round() as i16
    }
}

/// Laisse passer jusqu'au genou, puis écrase en douceur vers le plafond sans jamais l'atteindre.
fn soft_limit(sum: f32) -> f32 {
    let magnitude = sum.abs();
    if magnitude <= KNEE {
        return sum;
    }
    let room = CEILING - KNEE;
    let limited = KNEE + room * ((magnitude - KNEE) / room).tanh();
    limited.copysign(sum)
}

/// Le son du PC sur la ligne de temps de la voix : file de trames dont la première est celle qui
/// suit la dernière rendue.
pub struct SystemTrack {
    clock: AvClock,
    queue: VecDeque<i16>,
    /// Trames déjà rendues à la voie du son (silence de remplacement compris).
    consumed: u64,
}

pub type SharedTrack = Arc<Mutex<SystemTrack>>;

pub fn lock_track(track: &SharedTrack) -> MutexGuard<'_, SystemTrack> {
    track.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Default for SystemTrack {
    fn default() -> Self {
        Self {
            clock: AvClock::new(VOICE_SAMPLE_RATE),
            queue: VecDeque::new(),
            consumed: 0,
        }
    }
}

impl SystemTrack {
    /// Reçoit un paquet de la sortie son. `origin` : l'instant de la première image (commun avec la
    /// voix) ; sans elle le paquet est antérieur à la vidéo. `qpc_start` : l'instant du paquet, ou
    /// `None` si Windows doute de son heure (le paquet suit alors le son déjà reçu).
    pub fn push(&mut self, origin: Option<i64>, qpc_start: Option<i64>, samples: &[i16]) {
        let Some(origin) = origin else { return };
        if self.queue.len() / VOICE_CHANNELS >= MAX_QUEUE_FRAMES {
            return;
        }
        self.clock.set_origin(origin);
        let next = self.clock.current_qpc().unwrap_or(origin);
        let qpc = qpc_start.map_or(next, |qpc| qpc.min(next + MAX_GAP_TICKS));
        let alignment = self.clock.align_packet(qpc, samples.len() / VOICE_CHANNELS);
        let silence = alignment.silence_frames as usize * VOICE_CHANNELS;
        self.queue.extend(std::iter::repeat_n(0, silence));
        self.queue
            .extend(&samples[alignment.skip_frames * VOICE_CHANNELS..]);
    }

    /// Comme `push`, pour un paquet daté par l'horloge de Windows : `clock` est l'horloge commune de la
    /// vidéo, qui retire les pauses. Un paquet reçu pendant une pause est écarté, un autre daté après
    /// elle est ramené de sa durée : le son du PC reste calé sur la voix et l'image.
    pub fn push_on_clock(&mut self, clock: &AvClock, qpc_start: Option<i64>, samples: &[i16]) {
        let qpc = match qpc_start {
            Some(raw) => match clock.timeline_qpc(raw) {
                Some(timeline) => Some(timeline),
                None => return,
            },
            None if clock.is_paused() => return,
            None => None,
        };
        self.push(clock.origin(), qpc, samples);
    }

    /// Rend les `frames` trames suivantes ; ce qui n'est pas arrivé est du silence, et un paquet qui
    /// arrive trop tard pour cette place est écarté (la ligne de temps ne recule jamais).
    pub fn take(&mut self, frames: usize) -> Vec<i16> {
        let available = self.queue.len() / VOICE_CHANNELS;
        let given = available.min(frames);
        let mut taken: Vec<i16> = self.queue.drain(..given * VOICE_CHANNELS).collect();
        taken.resize(frames * VOICE_CHANNELS, 0);
        self.consumed += frames as u64;
        let position = duration_ticks_of(self.consumed);
        self.clock.fill_silence_to(position);
        taken
    }
}

/// Durée de `frames` trames en pas de 100 ns, arrondie vers le haut : ainsi l'horloge du son du PC
/// ne reste jamais une trame en deçà de ce qui a été rendu.
fn duration_ticks_of(frames: u64) -> i64 {
    let rate = i128::from(VOICE_SAMPLE_RATE);
    ((i128::from(frames) * i128::from(TICKS_PER_SECOND) + rate - 1) / rate) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames_of(value: i16, frames: usize) -> Vec<i16> {
        vec![value; frames * VOICE_CHANNELS]
    }

    #[test]
    fn voice_alone_goes_through_untouched() {
        let mut mix = AudioMix::default();
        let voice = frames_of(30_000, 100);
        assert_eq!(mix.mix(&voice, &frames_of(0, 100)), voice);
    }

    #[test]
    fn sum_never_wraps_around() {
        let mut mix = AudioMix::default();
        let mixed = mix.mix(&frames_of(32_000, 2_000), &frames_of(32_000, 2_000));
        assert!(mixed.iter().all(|&sample| sample >= 32_000));
    }

    #[test]
    fn take_pads_with_silence_and_keeps_the_timeline() {
        let mut track = SystemTrack::default();
        assert_eq!(track.take(2_000), frames_of(0, 2_000));
        // Un paquet daté dans le passé (déjà remplacé par 40 ms de silence) est écarté.
        track.push(Some(0), Some(0), &frames_of(5, 100));
        assert_eq!(track.take(100), frames_of(0, 100));
    }
}
