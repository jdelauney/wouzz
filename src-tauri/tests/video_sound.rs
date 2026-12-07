// US-013 (T44) : générer les sous-titres d'une vidéo qui n'en a pas. Une vraie petite vidéo avec son
// (fabriquée par l'encodeur de l'enregistrement, un son constant), le transcripteur est une doublure
// (aucun modèle, aucun réseau) ; la lecture de la piste son, le registre et l'écriture du `.srt` sont
// les vrais.

mod common;

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_cues::{Segment, srt_path_of};
use wouzz_lib::features::captions::infrastructure::video_sound::read_voice;
use wouzz_lib::features::captions::jobs::CaptionStatus;
use wouzz_lib::features::captions::{
    CaptionOption, CaptionService, TranscribeError, Transcriber, TranscriptionControl,
};
use wouzz_lib::features::recording::domain::video_format::VideoSize;
use wouzz_lib::features::recording::infrastructure::video_encoding::create_encoder;

/// 30 images par seconde, en centaines de nanosecondes.
const FRAME_TICKS: i64 = 333_333;
/// 1/30 s de son stéréo 48 kHz : 1 600 trames, 3 200 échantillons.
const SOUND_SAMPLES: usize = 3_200;
const TONE: i16 = 3_000;

/// Une vidéo de `frames` images (1/30 s chacune), avec un son constant.
fn make_video(path: &Path, frames: i64) {
    let size = VideoSize {
        width: 320,
        height: 240,
    };
    let mut encoder = create_encoder(path, size, true).expect("encodeur");
    let image = vec![90u8; 320 * 240 * 4];
    let sound: Vec<u8> = (0..SOUND_SAMPLES)
        .flat_map(|_| TONE.to_le_bytes())
        .collect();
    for index in 0..frames {
        encoder
            .send_frame_buffer(&image, index * FRAME_TICKS)
            .expect("image");
        encoder.send_audio_buffer(&sound, 0).expect("son");
    }
    encoder.finish().expect("vidéo finalisée");
}

/// Rend toujours la même réplique : il ne sert qu'à prouver que la voix lue arrive jusqu'ici.
struct Speaks;

impl Transcriber for Speaks {
    fn transcribe(
        &self,
        voice: &[f32],
        _control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        assert!(voice.len() > 16_000, "au moins une seconde de voix lue");
        Ok(vec![Segment {
            start_ms: 200,
            end_ms: 1_200,
            text: "Bonjour à tous".to_string(),
        }])
    }
}

fn service(folder: &TempFolder) -> CaptionService {
    CaptionService::new(
        CaptionOption::new(true),
        folder.0.join("modèle.bin"),
        folder.0.clone(),
        Arc::new(Speaks),
    )
}

#[test]
fn the_sound_track_comes_out_as_16_khz_mono() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier");
    let video = folder.0.join("tuto.mp4");
    make_video(&video, 60);

    let voice = read_voice(&video, &AtomicBool::new(false)).expect("son lu");

    // Deux secondes : autour de 32 000 échantillons (l'encodage du son peut ajouter un peu de silence).
    assert!((30_000..34_000).contains(&voice.len()), "{}", voice.len());
    let loud = voice.iter().filter(|&&s| s > 0.05).count();
    assert!(loud > 25_000, "le son constant se retrouve : {loud}");
}

#[test]
fn a_video_without_srt_gets_its_captions_from_its_sound() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier");
    let video = folder.0.join("tuto.mp4");
    make_video(&video, 60);

    let status = service(&folder).generate_from_video(&video, &video);

    assert_eq!(status, CaptionStatus::Created);
    let srt = fs::read_to_string(srt_path_of(&video)).expect(".srt écrit");
    assert!(srt.contains("Bonjour à tous"));
}

#[test]
fn a_video_with_almost_no_sound_says_no_speech_and_writes_nothing() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier");
    let video = folder.0.join("court.mp4");
    make_video(&video, 5);

    let status = service(&folder).generate_from_video(&video, &video);

    assert_eq!(status, CaptionStatus::NoSpeech);
    assert!(!srt_path_of(&video).exists());
}
