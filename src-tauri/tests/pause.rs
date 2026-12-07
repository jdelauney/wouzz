// US-015 : la pause ne laisse rien dans la vidéo (ni image, ni voix, ni son du PC), la durée est celle
// hors pauses, et le son reste calé après une reprise. L'horloge commune, la voix (`VoiceFeed`) et le
// son du PC (`SystemTrack`) sont les vrais ; seuls le micro et l'encodeur sont des doublures.
// « Arrêter » en pause : `pause_stop.rs`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use wouzz_lib::features::recording::domain::audio_mix::SystemTrack;
use wouzz_lib::features::recording::domain::av_clock::{
    AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE,
};
use wouzz_lib::features::recording::{
    AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead, RecordedTime, SharedClock,
    VoiceFeed,
};

/// Instant QPC de la première image (arbitraire : seul l'écart à l'origine compte).
const FIRST_FRAME_QPC: i64 = 7_300_000_000_000;
const SECOND: i64 = TICKS_PER_SECOND;
const PACKET_FRAMES: usize = 480;
const NORMAL: i16 = 1;
const TOP: i16 = 1_000;
/// Décalage maximal toléré par la spec : 0,02 s (plus un échantillon d'arrondi).
const MAX_OFFSET_TICKS: i64 = SECOND / 50 + SECOND / VOICE_SAMPLE_RATE as i64;

fn at(seconds: i64) -> i64 {
    FIRST_FRAME_QPC + seconds * SECOND
}

fn ticks_of(frames: u64) -> i64 {
    (frames as i128 * SECOND as i128 / VOICE_SAMPLE_RATE as i128) as i64
}

/// Une horloge dont la première image est à l'origine, avec deux pauses : de 120 s à 180 s, puis de
/// 240 s à 270 s (ou, pour les tests du son, 20 s à 30 s).
fn clock_with_pauses(pauses: &[(i64, i64)]) -> AvClock {
    let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
    clock.place_frame(at(0));
    for &(from, to) in pauses {
        clock.pause(at(from));
        clock.resume(at(to));
    }
    clock
}

#[test]
fn two_pauses_leave_a_video_as_long_as_the_time_outside_pauses() {
    // 5 minutes de calendrier : 2 min, pause 1 min, 1 min, pause 30 s, 30 s.
    let mut clock = clock_with_pauses(&[(120, 180), (240, 270)]);
    let frames = 300 * 30;
    let positions: Vec<i64> = (1..frames)
        .filter_map(|index| clock.place_frame(at(0) + index * SECOND / 30))
        .map(|timeline| timeline - FIRST_FRAME_QPC)
        .collect();

    // Hors pauses : 120 + 60 + 30 = 210 s d'images, sans trou ni image de la pause.
    let video_length = *positions.last().expect("des images") + SECOND / 30;
    assert!((video_length - 210 * SECOND).abs() <= SECOND / 30);
    assert_eq!(positions.len(), 210 * 30 - 1);
    assert!(
        positions
            .windows(2)
            .all(|pair| pair[1] - pair[0] <= SECOND / 30 + 1)
    );

    // Le chrono et la durée annoncée à la fin disent la même chose.
    let base = Instant::now();
    let mut time = RecordedTime::start(base);
    for (from, to) in [(120, 180), (240, 270)] {
        time.pause(base + Duration::from_secs(from));
        time.resume(base + Duration::from_secs(to));
    }
    assert_eq!(
        time.elapsed(base + Duration::from_secs(300)),
        Duration::from_secs(210)
    );
}

/// Un micro qui livre des paquets de 10 ms de `NORMAL`, dont un « top » à `top_at` ; il continue de
/// livrer pendant la pause, comme un vrai micro (la voie de la voix doit les écarter).
struct SteadyMicrophone {
    next_packet: i64,
    last_packet: i64,
    top_packet: i64,
}

impl Microphone for SteadyMicrophone {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        if self.next_packet > self.last_packet {
            return Ok(MicrophoneRead::Ended);
        }
        let index = self.next_packet;
        self.next_packet += 1;
        let value = if index == self.top_packet {
            TOP
        } else {
            NORMAL
        };
        Ok(MicrophoneRead::Packet(AudioPacket {
            qpc_start: at(0) + index * SECOND / 100,
            samples: vec![value; PACKET_FRAMES * VOICE_CHANNELS],
        }))
    }
}

/// Ce que l'encodeur a reçu : combien de trames, où est le « top », combien de silence inséré.
#[derive(Default)]
struct Received {
    frames: u64,
    top_index: Option<u64>,
    silent_frames: u64,
}

struct CountingSink(Arc<Mutex<Received>>);

impl AudioSink for CountingSink {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        let mut received = self.0.lock().expect("réception");
        for frame in samples.as_chunks::<VOICE_CHANNELS>().0 {
            if frame[0] == TOP && received.top_index.is_none() {
                received.top_index = Some(received.frames);
            }
            received.silent_frames += u64::from(frame[0] == 0);
            received.frames += 1;
        }
        Ok(())
    }
}

#[test]
fn voice_stays_in_step_with_the_image_after_a_resume() {
    // 6 s de micro ; pause de 2 s à 3 s ; le « top » est dit à 4 s, une seconde après la reprise.
    let clock: SharedClock = Arc::new(Mutex::new(clock_with_pauses(&[(2, 3)])));
    let received = Arc::new(Mutex::new(Received::default()));
    let mut feed = VoiceFeed::new(Arc::clone(&clock), Box::new(CountingSink(received.clone())));
    let mut microphone = SteadyMicrophone {
        next_packet: 0,
        last_packet: 599,
        top_packet: 400,
    };
    feed.run(&mut microphone, &AtomicBool::new(false))
        .expect("la voix tourne");

    let received = received.lock().expect("réception");
    // L'image du « top » est à 4 s de calendrier, donc à 3 s dans la vidéo : la voix y est aussi.
    let image_position = clock
        .lock()
        .expect("horloge")
        .video_position(at(4))
        .expect("position");
    assert_eq!(image_position, 3 * SECOND);
    let voice_position = ticks_of(received.top_index.expect("le « top » est dans la vidéo"));
    assert!((voice_position - image_position).abs() <= MAX_OFFSET_TICKS);
    // Rien de la pause : 5 s de voix (6 s moins la seconde de pause), sans silence inséré à la place.
    assert!((ticks_of(received.frames) - 5 * SECOND).abs() <= MAX_OFFSET_TICKS);
    assert_eq!(received.silent_frames, 0);
}

#[test]
fn pc_sound_stays_in_step_with_the_image_after_a_resume() {
    // Le son du PC joue sans arrêt, pause comprise ; un « top » à 4 s, une seconde après la reprise.
    let clock = clock_with_pauses(&[(2, 3)]);
    let mut track = SystemTrack::default();
    for index in 0..600i64 {
        let value = if index == 400 { TOP } else { NORMAL };
        let samples = vec![value; PACKET_FRAMES * VOICE_CHANNELS];
        track.push_on_clock(&clock, Some(at(0) + index * SECOND / 100), &samples);
    }

    // La voie du son réclame 5 s de son du PC (la durée de la vidéo) et n'en trouve ni plus ni moins.
    let sound = track.take(5 * VOICE_SAMPLE_RATE as usize);
    let frames: Vec<i16> = sound.chunks(VOICE_CHANNELS).map(|frame| frame[0]).collect();
    let top_index = frames
        .iter()
        .position(|&sample| sample == TOP)
        .expect("le « top »");
    assert!((ticks_of(top_index as u64) - 3 * SECOND).abs() <= MAX_OFFSET_TICKS);
    assert!(frames.iter().filter(|&&sample| sample == 0).count() <= PACKET_FRAMES);
}

#[test]
fn silent_voice_does_not_write_silence_for_the_time_of_a_pause() {
    // Voix muette : le silence suit l'horloge, qui s'arrête pendant la pause.
    let clock: SharedClock = Arc::new(Mutex::new(AvClock::new(VOICE_SAMPLE_RATE)));
    clock.lock().expect("horloge").place_frame(at(0));
    let received = Arc::new(Mutex::new(Received::default()));
    let mut feed = VoiceFeed::new(Arc::clone(&clock), Box::new(CountingSink(received.clone())));
    let stop = AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(300));
            clock.lock().expect("horloge").pause(at(1));
            thread::sleep(Duration::from_millis(700));
            clock.lock().expect("horloge").resume(at(2));
            thread::sleep(Duration::from_millis(300));
            stop.store(true, Ordering::Release);
        });
        feed.run_silent(&stop).expect("voix muette");
    });

    // 600 ms d'enregistrement, 700 ms de pause : la voix n'a pas plus de 900 ms de silence.
    let silence =
        Duration::from_secs_f64(received.lock().expect("réception").frames as f64 / 48_000.0);
    assert!(
        silence >= Duration::from_millis(400),
        "silence de {silence:?}"
    );
    assert!(
        silence <= Duration::from_millis(900),
        "silence de {silence:?}"
    );
}
