// Le son du PC mélangé à la voix, sur l'horloge commune. La voix passe par le vrai `VoiceFeed` et le
// vrai `MixingSink` ; le micro est une doublure, et une seconde doublure joue le fil du son du PC :
// elle dépose ses paquets dans la piste, avec 10 ms de retard sur la voix, comme un vrai second fil.
// L'encodeur est remplacé par un collecteur d'échantillons.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use wouzz_lib::features::recording::domain::audio_mix::{SharedTrack, SystemTrack, lock_track};
use wouzz_lib::features::recording::domain::av_clock::{
    AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE,
};
use wouzz_lib::features::recording::{
    AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead, MixingSink, SharedClock,
    VoiceFeed,
};

/// Instant QPC de la première image (arbitraire : seul l'écart à l'origine compte).
const ORIGIN: i64 = 7_300_000_000_000;
const PACKET_FRAMES: u64 = 480;
/// Un paquet de 480 trames dure 10 ms.
const PACKET_TICKS: i64 = TICKS_PER_SECOND / 100;
const PACKETS_PER_SECOND: u64 = 100;
const RATE: usize = VOICE_SAMPLE_RATE as usize;
/// Décalage maximal toléré par la spec : 0,02 s (plus un échantillon d'arrondi).
const MAX_OFFSET_TICKS: i64 = TICKS_PER_SECOND / 50 + TICKS_PER_SECOND / VOICE_SAMPLE_RATE as i64;

/// Ce que joue le son du PC : une valeur par trame de la carte son, à partir d'un paquet donné, sur
/// une carte son qui va `speed` fois plus vite que l'horloge de Windows.
struct SystemScript {
    value: Box<dyn Fn(u64) -> i16>,
    speed: f64,
    from_packet: u64,
}

struct Scenario {
    seconds: u64,
    voice: fn(u64) -> i16,
    system: Option<SystemScript>,
}

/// Micro doublé, et fil du son du PC doublé. Le fil du son du PC livre chaque paquet de sa carte son
/// 10 ms après l'instant où il a été capté (même sur une carte son un peu plus rapide, qui livre donc
/// un peu plus de paquets par seconde que la voix).
struct Rig {
    track: SharedTrack,
    scenario: Scenario,
    next: u64,
    next_system: u64,
}

impl Rig {
    /// Instant réel (QPC) où la carte son du PC a capté ce paquet.
    fn system_packet_qpc(&self, index: u64, speed: f64) -> i64 {
        let first = index * PACKET_FRAMES;
        ORIGIN + (first as f64 * 1e7 / (RATE as f64 * speed)) as i64
    }

    /// Dépose les paquets du son du PC captés plus de 10 ms avant `now`.
    fn deposit_system_packets(&mut self, now: i64) {
        let Some(script) = &self.scenario.system else {
            return;
        };
        let (speed, from) = (script.speed, script.from_packet);
        while self.system_packet_qpc(self.next_system, speed) + PACKET_TICKS <= now {
            let index = self.next_system;
            self.next_system += 1;
            if index < from {
                continue;
            }
            let first = index * PACKET_FRAMES;
            let samples: Vec<i16> = (first..first + PACKET_FRAMES)
                .flat_map(|frame| {
                    [(self.scenario.system.as_ref().unwrap().value)(frame); VOICE_CHANNELS]
                })
                .collect();
            let qpc = self.system_packet_qpc(index, speed);
            lock_track(&self.track).push(Some(ORIGIN), Some(qpc), &samples);
        }
    }
}

impl Microphone for Rig {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        let now = ORIGIN + self.next as i64 * PACKET_TICKS;
        self.deposit_system_packets(now);
        if self.next >= self.scenario.seconds * PACKETS_PER_SECOND {
            return Ok(MicrophoneRead::Ended);
        }
        let first = self.next * PACKET_FRAMES;
        let samples = (first..first + PACKET_FRAMES)
            .flat_map(|frame| [(self.scenario.voice)(frame); VOICE_CHANNELS])
            .collect();
        let packet = AudioPacket {
            qpc_start: now,
            samples,
        };
        self.next += 1;
        Ok(MicrophoneRead::Packet(packet))
    }
}

struct Collector(Arc<Mutex<Vec<i16>>>);

impl AudioSink for Collector {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        self.0.lock().unwrap().extend_from_slice(samples);
        Ok(())
    }
}

/// Enregistre le scénario et rend ce que l'encodeur a reçu, en un échantillon par trame (canal gauche).
fn record(scenario: Scenario) -> Vec<i16> {
    let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
    clock.set_origin(ORIGIN);
    let clock: SharedClock = Arc::new(Mutex::new(clock));
    let track: SharedTrack = Arc::new(Mutex::new(SystemTrack::default()));
    let received = Arc::new(Mutex::new(Vec::new()));
    let sink = MixingSink::new(Box::new(Collector(received.clone())), Arc::clone(&track));
    let mut rig = Rig {
        track,
        scenario,
        next: 0,
        next_system: 0,
    };
    {
        let mut feed = VoiceFeed::new(clock, Box::new(sink));
        feed.run(&mut rig, &AtomicBool::new(false)).unwrap();
        // Le feed (et son mélange) se ferme ici : la voix retenue part avec la fin de la vidéo.
    }
    let samples = std::mem::take(&mut *received.lock().unwrap());
    samples.iter().step_by(VOICE_CHANNELS).copied().collect()
}

fn pulse_at(start: u64, frames: u64, level: i16) -> impl Fn(u64) -> i16 {
    move |frame| {
        if (start..start + frames).contains(&frame) {
            level
        } else {
            0
        }
    }
}

#[test]
fn voice_and_pc_sound_are_mixed_on_the_common_clock() {
    // Voix douce et continue (sous le seuil de baisse), sonnerie de 10 ms à 1 s pile.
    let output = record(Scenario {
        seconds: 2,
        voice: |_| 500,
        system: Some(SystemScript {
            value: Box::new(pulse_at(RATE as u64, 480, 8_000)),
            speed: 1.0,
            from_packet: 0,
        }),
    });
    assert_eq!(output.len(), 2 * RATE, "autant de son que de voix");
    let first_ring = output.iter().position(|&s| s != 500).expect("sonnerie");
    assert_eq!(first_ring, RATE, "la sonnerie tombe à 1 s");
    assert_eq!(output[first_ring], 8_500, "voix et sonnerie, ensemble");
    assert_eq!(output[first_ring + 479], 8_500);
    assert_eq!(output[first_ring + 480], 500);
}

#[test]
fn pc_sound_is_lowered_while_the_voice_speaks() {
    // La voix parle pendant 2 s puis se tait ; le son du PC joue tout du long.
    let output = record(Scenario {
        seconds: 5,
        voice: |frame| if frame < 2 * RATE as u64 { 3_000 } else { 0 },
        system: Some(SystemScript {
            value: Box::new(|_| 8_000),
            speed: 1.0,
            from_packet: 0,
        }),
    });
    // Voix qui parle, baisse établie : 3 000 + 8 000 × 0,5.
    assert_eq!(output[RATE], 7_000);
    // Voix tue depuis plus d'une seconde : le son du PC est revenu à plein niveau.
    assert_eq!(output[4 * RATE], 8_000);
}

#[test]
fn sum_is_limited_without_saturation() {
    let output = record(Scenario {
        seconds: 2,
        voice: |_| 30_000,
        system: Some(SystemScript {
            value: Box::new(|_| 30_000),
            speed: 1.0,
            from_packet: 0,
        }),
    });
    // Jamais de repli de signe (dépassement) : la somme est écrasée en douceur sous le plafond.
    assert!(output.iter().all(|&s| (30_000..=i16::MAX).contains(&s)));
    // Une fois la baisse du son du PC établie, le plafond n'est même pas atteint.
    assert!(output[RATE..].iter().all(|&s| s < i16::MAX));
}

#[test]
fn silence_when_the_pc_sound_delivers_nothing() {
    // Aucun paquet du son du PC pendant tout l'enregistrement : la voix passe, intacte, sans attente.
    let output = record(Scenario {
        seconds: 3,
        voice: |frame| (frame % 1_000) as i16 + 100,
        system: None,
    });
    assert_eq!(output.len(), 3 * RATE);
    assert!(
        output
            .iter()
            .enumerate()
            .all(|(frame, &s)| s == (frame % 1_000) as i16 + 100)
    );
}

#[test]
fn pc_sound_starting_late_lands_at_its_real_place() {
    // Rien ne joue pendant 3 s (le loopback ne dit rien), puis une sonnerie de 10 ms à 3 s pile.
    let output = record(Scenario {
        seconds: 4,
        voice: |_| 0,
        system: Some(SystemScript {
            value: Box::new(pulse_at(3 * RATE as u64, 480, 6_000)),
            speed: 1.0,
            from_packet: 290,
        }),
    });
    assert_eq!(output.iter().position(|&s| s != 0), Some(3 * RATE));
}

#[test]
fn clock_shared_at_30th_minute_keeps_pc_sound_and_image_together() {
    // Carte son du PC 100 ppm trop rapide : compté en trames, le « top » (100 ms de son) arriverait
    // 0,18 s trop tôt.
    let speed = 1.0001;
    let thirty_minutes = 30 * 60 * TICKS_PER_SECOND;
    let top_at = thirty_minutes - 3 * TICKS_PER_SECOND / 100;
    let top_device_frame = (top_at as f64 * speed * RATE as f64 / 1e7) as u64;
    let output = record(Scenario {
        seconds: 30 * 60 + 5,
        voice: |_| 0,
        system: Some(SystemScript {
            value: Box::new(pulse_at(top_device_frame, 4_800, 9_000)),
            speed,
            from_packet: 0,
        }),
    });
    let top = output.iter().position(|&s| s == 9_000).expect("le « top »");
    let position = (top as i128 * TICKS_PER_SECOND as i128 / RATE as i128) as i64;
    let offset = (position - top_at).abs();
    assert!(offset <= MAX_OFFSET_TICKS, "décalage de {offset} x 100 ns");
}
