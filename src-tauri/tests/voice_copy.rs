// US-012 : la copie de la voix pour les sous-titres. Le vrai `VoiceFeed` (recalage sur `AvClock`,
// silence pour un trou, pause retirée) alimente la vraie copie ; seuls le micro et l'encodeur sont
// des doublures. La position d'un échantillon de la copie doit être l'instant dans la vidéo.
// Le service des sous-titres, lui, est essayé avec un transcripteur doublé (aucun modèle).

mod common;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_cues::Segment;
use wouzz_lib::features::captions::infrastructure::voice_copy::{
    COPY_SAMPLE_RATE, VoiceCopy, VoiceCopySink,
};
use wouzz_lib::features::captions::{
    CaptionOutcome, TranscribeError, Transcriber, TranscriptionControl, write_captions,
};
use wouzz_lib::features::recording::domain::av_clock::{
    AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE,
};
use wouzz_lib::features::recording::{
    AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead, VoiceFeed,
};

const SECOND: i64 = TICKS_PER_SECOND;
const FIRST_FRAME_QPC: i64 = 7_300_000_000_000;
const PACKET_FRAMES: usize = 480;
/// Valeur des paquets de voix ; le silence vaut 0.
const VOICE: i16 = 3_000;

struct NullSink;

impl AudioSink for NullSink {
    fn write(&mut self, _samples: &[i16]) -> Result<(), MicrophoneError> {
        Ok(())
    }
}

/// Un micro qui rend ces paquets puis s'arrête.
struct ScriptedMicrophone(std::vec::IntoIter<AudioPacket>);

impl Microphone for ScriptedMicrophone {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        Ok(self
            .0
            .next()
            .map_or(MicrophoneRead::Ended, MicrophoneRead::Packet))
    }
}

/// Des paquets de 10 ms de voix, datés chaque 10 ms à partir de `from_s`, jusqu'à `to_s` (secondes).
fn voice_packets(from_s: i64, to_s: i64) -> Vec<AudioPacket> {
    let step = SECOND / 100;
    (from_s * 100..to_s * 100)
        .map(|index| AudioPacket {
            qpc_start: FIRST_FRAME_QPC + index * step,
            samples: vec![VOICE; PACKET_FRAMES * VOICE_CHANNELS],
        })
        .collect()
}

fn copied_samples(copy: &VoiceCopy) -> Vec<f32> {
    copy.read_samples().expect("copie lisible")
}

/// Enregistre `packets` (une pause de 3 s à 10 s) avec la vraie horloge, et rend la copie.
fn record_with_pause(folder: &TempFolder, packets: Vec<AudioPacket>) -> VoiceCopy {
    let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
    clock.place_frame(FIRST_FRAME_QPC);
    clock.pause(FIRST_FRAME_QPC + 3 * SECOND);
    clock.resume(FIRST_FRAME_QPC + 10 * SECOND);
    let (copy, writer) = VoiceCopy::create_in(&folder.0, "test").expect("copie créée");
    let sink = VoiceCopySink::new(Box::new(NullSink), writer);
    let mut feed = VoiceFeed::new(Arc::new(Mutex::new(clock)), Box::new(sink));
    let mut microphone = ScriptedMicrophone(packets.into_iter());
    feed.run(&mut microphone, &AtomicBool::new(false))
        .expect("voix écrite");
    drop(feed);
    copy
}

// Avec une pause, la copie n'a ni la pause ni de décalage : parole 0-3 s, pause, parole dès 10 s
#[test]
fn the_voice_copy_is_placed_on_the_video_clock_with_the_pause_removed() {
    let folder = TempFolder::new();
    let mut packets = voice_packets(0, 3);
    packets.extend(voice_packets(10, 12));

    let copy = record_with_pause(&folder, packets);
    let samples = copied_samples(&copy);

    // 3 s avant la pause + 2 s après : la pause de 7 s n'existe pas dans la copie.
    let rate = COPY_SAMPLE_RATE as usize;
    assert!(
        samples.len().abs_diff(5 * rate) <= rate / 20,
        "{}",
        samples.len()
    );
    assert!(samples[rate].abs() > 0.05, "parole à 1 s");
    assert!(
        samples[3 * rate + rate / 2].abs() > 0.05,
        "parole reprise à 3,5 s"
    );
}

// Un trou de voix est du silence dans la copie, à sa place
#[test]
fn a_hole_in_the_voice_is_silence_at_the_right_place() {
    let folder = TempFolder::new();
    let mut packets = voice_packets(0, 1);
    packets.extend(voice_packets(2, 3));
    let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
    clock.place_frame(FIRST_FRAME_QPC);
    let (copy, writer) = VoiceCopy::create_in(&folder.0, "trou").expect("copie créée");
    let sink = VoiceCopySink::new(Box::new(NullSink), writer);
    let mut feed = VoiceFeed::new(Arc::new(Mutex::new(clock)), Box::new(sink));
    let mut microphone = ScriptedMicrophone(packets.into_iter());
    feed.run(&mut microphone, &AtomicBool::new(false))
        .expect("voix");
    drop(feed);

    let samples = copied_samples(&copy);
    let rate = COPY_SAMPLE_RATE as usize;
    assert!(samples[rate / 2].abs() > 0.05);
    assert!(samples[rate + rate / 2].abs() < 0.001, "silence à 1,5 s");
    assert!(samples[2 * rate + rate / 2].abs() > 0.05);
}

/// Un transcripteur qui rend toujours ces segments.
struct Fixed(Vec<Segment>);

impl Transcriber for Fixed {
    fn transcribe(
        &self,
        _voice: &[f32],
        _control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        Ok(self.0.clone())
    }
}

fn recorded_copy(folder: &TempFolder) -> VoiceCopy {
    record_with_pause(folder, voice_packets(0, 2))
}

fn speech(text: &str) -> Segment {
    Segment {
        start_ms: 500,
        end_ms: 1_800,
        text: text.to_string(),
    }
}

// Le .srt est du même nom que la vidéo, à côté ; la copie de la voix est effacée
#[test]
fn captions_are_written_next_to_the_video_and_the_copy_is_deleted() {
    let folder = TempFolder::new();
    let copy = recorded_copy(&folder);
    let video = folder.0.join("TCD – épisode 1.mp4");

    let outcome = write_captions(
        &Fixed(vec![speech("tableau croisé dynamique")]),
        &copy,
        &video,
        TranscriptionControl::none(),
    );

    let expected = folder.0.join("TCD – épisode 1.srt");
    assert_eq!(outcome, Ok(CaptionOutcome::Written(expected.clone())));
    let text = std::fs::read_to_string(expected).expect("srt écrit");
    assert!(text.contains("00:00:00,500 --> 00:00:01,800\ntableau croisé dynamique"));
    assert!(copy.read_samples().is_err(), "copie effacée");
}

// Sans parole, aucun fichier
#[test]
fn no_speech_writes_no_file() {
    let folder = TempFolder::new();
    let copy = recorded_copy(&folder);
    let video = folder.0.join("vide.mp4");

    let outcome = write_captions(
        &Fixed(Vec::new()),
        &copy,
        &video,
        TranscriptionControl::none(),
    );

    assert_eq!(outcome, Ok(CaptionOutcome::NoSpeech));
    assert!(!folder.0.join("vide.srt").exists());
}
