// L'horloge commune retire les pauses de la ligne de temps : une image ou un paquet daté dans une
// pause est écarté, ceux d'après sont ramenés de la durée de la pause.

use wouzz_lib::features::recording::domain::av_clock::{
    AvClock, TICKS_PER_SECOND, VOICE_SAMPLE_RATE,
};

const PACKET: usize = 480; // 10 ms à 48 kHz
const TEN_MS: i64 = TICKS_PER_SECOND / 100;

fn clock_at(origin: i64) -> AvClock {
    let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
    clock.set_origin(origin);
    clock
}

#[test]
fn frames_and_packets_inside_a_pause_are_dropped_and_later_ones_move_back() {
    let mut clock = clock_at(0);
    clock.pause(10 * TEN_MS);
    clock.resume(30 * TEN_MS);
    assert_eq!(clock.place_frame(5 * TEN_MS), Some(5 * TEN_MS));
    assert_eq!(clock.place_frame(20 * TEN_MS), None);
    assert_eq!(clock.place_frame(30 * TEN_MS), Some(10 * TEN_MS));
    assert_eq!(clock.video_position(31 * TEN_MS), Some(11 * TEN_MS));
    assert_eq!(clock.align_packet(20 * TEN_MS, PACKET).skip_frames, PACKET);
}

#[test]
fn open_pause_drops_everything_after_its_start() {
    let mut clock = clock_at(0);
    clock.pause(TEN_MS);
    assert!(clock.is_paused() && clock.has_paused());
    assert_eq!(clock.place_frame(TEN_MS - 1), Some(TEN_MS - 1));
    assert_eq!(clock.place_frame(TEN_MS), None);
    clock.resume(5 * TEN_MS);
    assert!(!clock.is_paused() && clock.has_paused());
}
