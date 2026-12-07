// US-012 (mesure, `#[ignore]` : lance vraiment whisper et exige le modèle posé à la main).
// Usage : WOUZZ_PERF_PCM=<voix 16 kHz mono 16 bits, sans en-tête> \
//   cargo test --release --test whisper_perf -- --ignored --nocapture
// Rend la durée de la voix, le temps de transcription et leur rapport (seuil : au plus 1).

use std::path::PathBuf;
use std::time::Instant;

use wouzz_lib::features::captions::domain::caption_cues::CaptionCues;
use wouzz_lib::features::captions::infrastructure::whisper_transcriber::WhisperTranscriber;
use wouzz_lib::features::captions::{MODEL_FILE_NAME, Transcriber, TranscriptionControl};

#[test]
#[ignore = "lance whisper : exige le modèle et un fichier de voix (WOUZZ_PERF_PCM)"]
fn transcription_time_stays_below_the_audio_duration() {
    let pcm = PathBuf::from(std::env::var("WOUZZ_PERF_PCM").expect("WOUZZ_PERF_PCM"));
    let bytes = std::fs::read(pcm).expect("voix lisible");
    let voice: Vec<f32> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| f32::from(i16::from_le_bytes(pair)) / 32_768.0)
        .collect();
    let model = PathBuf::from(std::env::var("LOCALAPPDATA").expect("LOCALAPPDATA"))
        .join("Wouzz")
        .join("models")
        .join(MODEL_FILE_NAME);

    let started = Instant::now();
    let segments = WhisperTranscriber::new(model)
        .transcribe(&voice, TranscriptionControl::none())
        .expect("transcription");
    let elapsed = started.elapsed().as_secs_f64();

    let audio_seconds = voice.len() as f64 / 16_000.0;
    println!(
        "voix : {audio_seconds:.1} s · transcription : {elapsed:.1} s · rapport : {:.2}",
        elapsed / audio_seconds
    );
    println!("{}", CaptionCues::from_segments(&segments).to_srt());
    assert!(
        elapsed <= audio_seconds,
        "transcription plus lente que la voix"
    );
}
