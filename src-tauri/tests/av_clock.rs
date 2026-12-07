// Cas limites du plan (sans scénario dans la spec) : la voix et l'image restent sur la même
// horloge. Le micro est remplacé par une doublure qui rejoue ce que fait un vrai micro : une
// carte son un peu plus rapide que l'horloge de Windows (dérive), ou des paquets perdus quand le
// PC est chargé. L'encodeur est remplacé par un compteur qui note où tombe le « top » de la voix.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use wouzz_lib::features::recording::domain::av_clock::{
    AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE,
};
use wouzz_lib::features::recording::{
    AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead, SharedClock, VoiceFeed,
};

/// Instant QPC de la première image (arbitraire : seul l'écart à l'origine compte).
const FIRST_FRAME_QPC: i64 = 7_300_000_000_000;
/// Le micro démarre quelques millisecondes après la première image.
const MIC_START_OFFSET: i64 = 30_000;
const PACKET_FRAMES: usize = 480;
const NORMAL: i16 = 1;
const TOP: i16 = 1_000;
/// Décalage maximal toléré par la spec : 0,02 s (plus un échantillon d'arrondi).
const MAX_OFFSET_TICKS: i64 = TICKS_PER_SECOND / 50 + TICKS_PER_SECOND / VOICE_SAMPLE_RATE as i64;
const THIRTY_MINUTES: i64 = 30 * 60 * TICKS_PER_SECOND;

/// Un micro qui dit « top » (échantillon fort) à un instant précis, et qui peut perdre des paquets.
struct FakeMicrophone {
    /// Vitesse de la carte son par rapport à l'horloge de Windows (1,0001 = 100 ppm trop rapide).
    speed: f64,
    next_packet: u64,
    last_packet: u64,
    /// Instant réel (100 ns depuis le début du micro) du « top ».
    top_at: i64,
    /// Fenêtre réelle pendant laquelle la carte son ne livre aucun paquet.
    lost: Option<(i64, i64)>,
}

impl FakeMicrophone {
    fn new(speed: f64, duration: i64, top_at: i64) -> Self {
        let device_frames = duration as f64 * speed * VOICE_SAMPLE_RATE as f64 / 1e7;
        Self {
            speed,
            next_packet: 0,
            last_packet: device_frames as u64 / PACKET_FRAMES as u64,
            top_at,
            lost: None,
        }
    }

    /// Instant réel (100 ns depuis le début du micro) du n-ième échantillon de la carte son.
    fn real_time_of(&self, device_frame: u64) -> i64 {
        (device_frame as f64 * 1e7 / (VOICE_SAMPLE_RATE as f64 * self.speed)) as i64
    }
}

impl Microphone for FakeMicrophone {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        loop {
            if self.next_packet > self.last_packet {
                return Ok(MicrophoneRead::Ended);
            }
            let first = self.next_packet * PACKET_FRAMES as u64;
            self.next_packet += 1;
            let start = self.real_time_of(first);
            if self
                .lost
                .is_some_and(|(from, to)| start >= from && start < to)
            {
                continue;
            }
            let mut top_done = false;
            let samples = (0..PACKET_FRAMES as u64)
                .flat_map(|offset| {
                    let is_top = !top_done && self.real_time_of(first + offset) >= self.top_at;
                    top_done |= is_top;
                    [if is_top { TOP } else { NORMAL }; VOICE_CHANNELS]
                })
                .collect();
            let qpc_start = FIRST_FRAME_QPC + MIC_START_OFFSET + start;
            return Ok(MicrophoneRead::Packet(AudioPacket { qpc_start, samples }));
        }
    }
}

/// Ce que l'encodeur a reçu, résumé : combien d'échantillons, où est le « top », et le plus long
/// silence (le micro ne donne jamais de zéro : un zéro est un silence inséré).
#[derive(Default)]
struct Received {
    frames: u64,
    top_index: Option<u64>,
    longest_silence: u64,
    current_silence: u64,
}

struct CountingSink(Arc<Mutex<Received>>);

impl AudioSink for CountingSink {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        let mut received = self.0.lock().unwrap();
        // Une trame = un échantillon par canal : on compte et on teste la trame entière.
        for frame in samples.as_chunks::<VOICE_CHANNELS>().0.iter() {
            assert!(frame.iter().all(|&sample| sample == frame[0]));
            let sample = frame[0];
            if sample == TOP && received.top_index.is_none() {
                received.top_index = Some(received.frames);
            }
            received.current_silence = if sample == 0 {
                received.current_silence + 1
            } else {
                0
            };
            received.longest_silence = received.longest_silence.max(received.current_silence);
            received.frames += 1;
        }
        Ok(())
    }
}

/// Fait passer la voix du micro doublé par `VoiceFeed`, l'image ayant déjà donné l'origine.
fn record(mut microphone: FakeMicrophone) -> (Received, AvClock) {
    let clock: SharedClock = Arc::new(Mutex::new(AvClock::new(VOICE_SAMPLE_RATE)));
    clock.lock().unwrap().set_origin(FIRST_FRAME_QPC);
    let received = Arc::new(Mutex::new(Received::default()));
    let mut feed = VoiceFeed::new(Arc::clone(&clock), Box::new(CountingSink(received.clone())));
    feed.run(&mut microphone, &AtomicBool::new(false)).unwrap();
    let received = std::mem::take(&mut *received.lock().unwrap());
    let clock = std::mem::replace(&mut *clock.lock().unwrap(), AvClock::new(VOICE_SAMPLE_RATE));
    (received, clock)
}

fn ticks_of(frames: u64) -> i64 {
    (frames as i128 * TICKS_PER_SECOND as i128 / VOICE_SAMPLE_RATE as i128) as i64
}

#[test]
fn clock_shared_at_30th_minute_keeps_sound_and_image_together() {
    // Carte son 100 ppm trop rapide : compté en échantillons, le « top » arriverait 0,18 s trop tôt.
    let speed = 1.0001;
    let top_at = THIRTY_MINUTES - MIC_START_OFFSET;
    let mic = FakeMicrophone::new(speed, THIRTY_MINUTES + 5 * TICKS_PER_SECOND, top_at);
    let naive_top = (top_at as f64 * speed * VOICE_SAMPLE_RATE as f64 / 1e7) as u64;
    let naive_error = (ticks_of(naive_top) - top_at).abs();
    assert!(
        naive_error > 5 * MAX_OFFSET_TICKS,
        "le scénario doit dériver"
    );

    let (received, clock) = record(mic);

    // L'image du clic à la 30e minute est à 30 min de l'origine ; la voix doit y être aussi.
    let image_position = clock
        .video_position(FIRST_FRAME_QPC + THIRTY_MINUTES)
        .unwrap();
    let voice_position = ticks_of(received.top_index.expect("le « top » est dans la vidéo"));
    let offset = (voice_position - image_position).abs();
    assert!(offset <= MAX_OFFSET_TICKS, "décalage de {offset} x 100 ns");
}

#[test]
fn hole_of_200_ms_in_sound_is_filled_with_silence_without_shifting_the_rest() {
    let hole = (10 * TICKS_PER_SECOND, 10 * TICKS_PER_SECOND + 2_000_000);
    let top_at = 20 * TICKS_PER_SECOND;
    let mut mic = FakeMicrophone::new(1.0, 30 * TICKS_PER_SECOND, top_at);
    mic.lost = Some(hole);

    let (received, _) = record(mic);

    // 200 ms de silence ont été insérés à la place des paquets perdus…
    let silence = ticks_of(received.longest_silence);
    assert!(
        (silence - 2_000_000).abs() <= MAX_OFFSET_TICKS,
        "silence de {silence}"
    );
    // …et le « top » qui suit le trou est resté à sa vraie place.
    let top_position = ticks_of(received.top_index.expect("le « top » est dans la vidéo"));
    let expected = top_at + MIC_START_OFFSET;
    assert!((top_position - expected).abs() <= MAX_OFFSET_TICKS);
}
