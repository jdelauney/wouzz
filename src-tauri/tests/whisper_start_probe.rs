// Sonde manuelle du calage des débuts de répliques (US-012, T78) : lancée à la main, jamais en suite
// automatique. Elle lit une vidéo et un modèle donnés par l'environnement (WOUZZ_PROBE_VIDEO,
// WOUZZ_PROBE_MODEL) et affiche le début de chaque réplique et le temps de transcription.
// `cargo test --test whisper_start_probe -- --ignored --nocapture`

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use wouzz_lib::features::captions::infrastructure::video_sound::read_voice;
use wouzz_lib::features::captions::infrastructure::whisper_transcriber::WhisperTranscriber;
use wouzz_lib::features::captions::{Transcriber, TranscriptionControl};

#[test]
#[ignore = "sonde manuelle : demande WOUZZ_PROBE_VIDEO et WOUZZ_PROBE_MODEL"]
fn print_the_start_of_each_cue() {
    let video = PathBuf::from(std::env::var("WOUZZ_PROBE_VIDEO").expect("WOUZZ_PROBE_VIDEO"));
    let model = PathBuf::from(std::env::var("WOUZZ_PROBE_MODEL").expect("WOUZZ_PROBE_MODEL"));
    let voice = read_voice(&video, &AtomicBool::new(false)).expect("son de la vidéo");
    let started = Instant::now();
    let segments = WhisperTranscriber::new(model)
        .transcribe(&voice, TranscriptionControl::none())
        .expect("transcription");
    println!(
        "temps de transcription : {:.1} s",
        started.elapsed().as_secs_f32()
    );
    for segment in segments {
        println!(
            "{:6.2} -> {:6.2} | {}",
            segment.start_ms as f32 / 1000.0,
            segment.end_ms as f32 / 1000.0,
            segment.text.trim()
        );
    }
}
