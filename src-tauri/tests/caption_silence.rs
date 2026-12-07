// US-012 (T40) : sans parole, aucun fichier ; les inventions de whisper sur un silence sont écartées ;
// le `.srt` suit la vidéo renommée ; un `.srt` impossible à écrire laisse la vidéo intacte.
// Le transcripteur est une doublure (aucun modèle) ; l'écriture et le renommage sont les vrais.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_cues::{Segment, is_speech, srt_path_of};
use wouzz_lib::features::captions::infrastructure::voice_copy::VoiceCopy;
use wouzz_lib::features::captions::jobs::{CaptionJobs, move_srt};
use wouzz_lib::features::captions::{
    CaptionOutcome, TranscribeError, Transcriber, TranscriptionControl, write_captions,
    write_captions_following,
};

/// Rend les segments donnés, quels qu'ils soient.
struct Says(Vec<Segment>);

impl Transcriber for Says {
    fn transcribe(
        &self,
        _voice: &[f32],
        _control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        Ok(self.0.clone())
    }
}

fn one_segment() -> Vec<Segment> {
    vec![Segment {
        start_ms: 500,
        end_ms: 1_800,
        text: "tableau croisé dynamique".to_string(),
    }]
}

fn copy_in(folder: &TempFolder) -> VoiceCopy {
    VoiceCopy::create_in(&folder.0, "essai")
        .expect("copie créée")
        .0
}

// segments vides ou de silence écartés
#[test]
fn empty_or_silent_segments_are_dropped() {
    assert!(is_speech("tableau croisé dynamique", 0.05));
    assert!(!is_speech("", 0.0));
    assert!(!is_speech("   \n", 0.0));
    assert!(!is_speech("Sous-titres réalisés par la communauté", 0.95));
    assert!(!is_speech("bonjour", f32::NAN));
}

// aucune réplique : aucun fichier
#[test]
fn no_cue_means_no_file_and_the_copy_is_deleted() {
    let folder = TempFolder::new();
    let video = folder.0.join("TCD – épisode 1.mp4");

    let outcome = write_captions(
        &Says(Vec::new()),
        &copy_in(&folder),
        &video,
        TranscriptionControl::none(),
    );

    assert_eq!(outcome, Ok(CaptionOutcome::NoSpeech));
    assert!(!srt_path_of(&video).exists());
    assert!(!folder.0.join("essai.pcm").exists());
}

// nom du .srt qui suit la vidéo
#[test]
fn the_srt_has_the_name_of_the_video() {
    let video = PathBuf::from("C:/Vidéos/Wouzz/TCD – épisode 2.mp4");
    assert_eq!(
        srt_path_of(&video),
        PathBuf::from("C:/Vidéos/Wouzz/TCD – épisode 2.srt")
    );
}

#[test]
fn renaming_the_video_renames_its_existing_srt() {
    let folder = TempFolder::new();
    std::fs::create_dir_all(&folder.0).expect("dossier");
    let (old, new) = (folder.0.join("a.mp4"), folder.0.join("TCD – épisode 2.mp4"));
    std::fs::write(srt_path_of(&old), "1\n").expect("srt");

    CaptionJobs::default().video_renamed(&old, &old, &new);

    assert!(!srt_path_of(&old).exists());
    assert_eq!(
        std::fs::read_to_string(srt_path_of(&new)).ok().as_deref(),
        Some("1\n")
    );
}

#[test]
fn renaming_never_overwrites_another_srt_and_ignores_a_missing_one() {
    let folder = TempFolder::new();
    std::fs::create_dir_all(&folder.0).expect("dossier");
    let (old, new) = (folder.0.join("a.mp4"), folder.0.join("b.mp4"));
    assert!(!move_srt(&old, &new));
    std::fs::write(srt_path_of(&old), "ancien").expect("srt");
    std::fs::write(srt_path_of(&new), "autre").expect("srt");

    assert!(!move_srt(&old, &new));

    assert_eq!(
        std::fs::read_to_string(srt_path_of(&new)).ok().as_deref(),
        Some("autre")
    );
    assert!(srt_path_of(&old).exists());
}

// vidéo renommée pendant la transcription : le .srt prend le nouveau nom
#[test]
fn a_video_renamed_during_the_transcription_gets_its_srt_under_the_new_name() {
    let folder = TempFolder::new();
    let old = folder.0.join("a.mp4");
    let new = folder.0.join("TCD – épisode 2.mp4");
    let current = Arc::new(Mutex::new(old.clone()));
    let now = Arc::clone(&current);

    // Le créateur renomme au moment où whisper rend ses segments.
    let outcome = write_captions_following(
        &Says(one_segment()),
        &copy_in(&folder),
        TranscriptionControl::none(),
        &move || now.lock().expect("nom").clone(),
    );
    assert_eq!(outcome, Ok(CaptionOutcome::Written(srt_path_of(&old))));
    *current.lock().expect("nom") = new.clone();
    CaptionJobs::default().video_renamed(&old, &old, &new);

    assert!(srt_path_of(&new).is_file());
    assert!(!srt_path_of(&old).exists());
}

// disque plein / dossier refusé : message dédié, aucun fichier, copie effacée
#[test]
fn an_unwritable_srt_is_reported_and_leaves_no_file() {
    let folder = TempFolder::new();
    let video = folder.0.join("dossier absent").join("TCD.mp4");

    let outcome = write_captions(
        &Says(one_segment()),
        &copy_in(&folder),
        &video,
        TranscriptionControl::none(),
    );

    assert_eq!(outcome, Err(TranscribeError::CannotWrite));
    assert!(!folder.0.join("essai.pcm").exists());
}
