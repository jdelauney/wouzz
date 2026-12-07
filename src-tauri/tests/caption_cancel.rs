// US-012 (T38) : suivre l'avancement de la transcription et pouvoir l'annuler. Le transcripteur est
// une doublure (aucun modèle) ; le registre, le service et l'écriture du `.srt` sont les vrais.

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_cues::Segment;
use wouzz_lib::features::captions::infrastructure::voice_copy::VoiceCopy;
use wouzz_lib::features::captions::jobs::{CaptionJobs, CaptionStatus};
use wouzz_lib::features::captions::{
    CaptionOption, CaptionService, TranscribeError, Transcriber, TranscriptionControl,
    write_captions,
};

const WAIT: Duration = Duration::from_secs(10);

/// Annoncée 10 % puis 45 %, elle attend ensuite l'arrêt demandé (comme whisper qui tourne).
struct UntilCancelled;

impl Transcriber for UntilCancelled {
    fn transcribe(
        &self,
        _voice: &[f32],
        mut control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        (control.progress)(10);
        (control.progress)(45);
        while !control.cancel.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(5));
        }
        Err(TranscribeError::Cancelled)
    }
}

/// Annonce son avancement puis rend une réplique.
struct Speaks;

impl Transcriber for Speaks {
    fn transcribe(
        &self,
        _voice: &[f32],
        mut control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        (control.progress)(60);
        Ok(vec![Segment {
            start_ms: 500,
            end_ms: 1_800,
            text: "tableau croisé dynamique".to_string(),
        }])
    }
}

/// Demande l'arrêt au moment où whisper rend sa réplique : l'annulation arrive en dernier.
struct CancelsWhileSpeaking(Arc<AtomicBool>);

impl Transcriber for CancelsWhileSpeaking {
    fn transcribe(
        &self,
        voice: &[f32],
        control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        self.0.store(true, Ordering::Relaxed);
        Speaks.transcribe(voice, control)
    }
}

fn service(folder: &TempFolder, transcriber: Arc<dyn Transcriber>) -> CaptionService {
    let model = folder.0.join("modèle.bin");
    CaptionService::new(
        CaptionOption::new(true),
        model,
        folder.0.clone(),
        transcriber,
    )
}

/// Une copie de voix (vide : la doublure n'en lit rien) et le chemin de la vidéo qu'elle accompagne.
fn copy_and_video(folder: &TempFolder) -> (VoiceCopy, PathBuf) {
    let (copy, _writer) = VoiceCopy::create_in(&folder.0, "essai").expect("copie créée");
    (copy, folder.0.join("TCD – épisode 1.mp4"))
}

/// Les états annoncés à la fenêtre de fin, dans l'ordre.
fn record_statuses(jobs: &CaptionJobs) -> Arc<Mutex<Vec<CaptionStatus>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    jobs.set_listener(Box::new(move |_video: &Path, status: &CaptionStatus| {
        sink.lock().expect("états").push(*status);
    }));
    seen
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(started.elapsed() < WAIT, "trop long : {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

// L'avancement s'annonce, puis « Sous-titres créés » quand le .srt est écrit
#[test]
fn progress_is_announced_then_the_captions_are_created() {
    let folder = TempFolder::new();
    let service = service(&folder, Arc::new(Speaks));
    let seen = record_statuses(service.jobs());
    let (copy, video) = copy_and_video(&folder);

    service.transcribe_in_background(copy, video.clone());

    wait_until("sous-titres créés", || {
        service.jobs().status(&video) == Some(CaptionStatus::Created)
    });
    let statuses = seen.lock().expect("états").clone();
    assert_eq!(
        statuses,
        vec![
            CaptionStatus::Transcribing { percent: 0 },
            CaptionStatus::Transcribing { percent: 60 },
            CaptionStatus::Created,
        ]
    );
    assert!(video.with_extension("srt").is_file());
}

// « Annuler » à 45 % : transcription arrêtée, aucun .srt, copie effacée
#[test]
fn cancelling_stops_the_transcription_without_srt_and_deletes_the_copy() {
    let folder = TempFolder::new();
    let service = service(&folder, Arc::new(UntilCancelled));
    let (copy, video) = copy_and_video(&folder);
    let copy_file = folder.0.join("essai.pcm");
    service.transcribe_in_background(copy, video.clone());
    wait_until("45 %", || {
        service.jobs().status(&video) == Some(CaptionStatus::Transcribing { percent: 45 })
    });

    assert!(service.jobs().cancel(&video));

    assert_eq!(
        service.jobs().status(&video),
        Some(CaptionStatus::Cancelled)
    );
    wait_until("copie effacée", || !copy_file.exists());
    assert!(!video.with_extension("srt").exists());
    assert!(!video.with_extension("srt.tmp").exists());
}

// Annulée avant même son tour : rien n'est transcrit, la copie est effacée
#[test]
fn a_cancel_before_the_turn_transcribes_nothing() {
    let folder = TempFolder::new();
    let (copy, video) = copy_and_video(&folder);
    let control = TranscriptionControl::none();
    control.cancel.store(true, Ordering::Relaxed);

    let outcome = write_captions(&Speaks, &copy, &video, control);

    assert_eq!(outcome, Err(TranscribeError::Cancelled));
    assert!(!folder.0.join("essai.pcm").exists());
    assert!(!video.with_extension("srt").exists());
}

// L'arrêt demandé alors que whisper a déjà fini : aucun .srt n'est écrit
#[test]
fn a_cancel_after_the_last_segment_writes_no_file() {
    let folder = TempFolder::new();
    let (copy, video) = copy_and_video(&folder);
    let control = TranscriptionControl::none();
    let cancel = Arc::clone(&control.cancel);

    let outcome = write_captions(&CancelsWhileSpeaking(cancel), &copy, &video, control);

    assert_eq!(outcome, Err(TranscribeError::Cancelled));
    assert!(!video.with_extension("srt").exists());
}

// Une transcription finie ne s'annule plus
#[test]
fn a_finished_transcription_cannot_be_cancelled() {
    let folder = TempFolder::new();
    let service = service(&folder, Arc::new(Speaks));
    let (copy, video) = copy_and_video(&folder);
    service.transcribe_in_background(copy, video.clone());
    wait_until("sous-titres créés", || {
        service.jobs().status(&video) == Some(CaptionStatus::Created)
    });

    assert!(!service.jobs().cancel(&video));
    assert_eq!(service.jobs().status(&video), Some(CaptionStatus::Created));
}

// Fenêtre fermée : la transcription continue, son suivi s'efface une fois finie
#[test]
fn closing_the_window_keeps_the_transcription_and_forgets_it_when_done() {
    let folder = TempFolder::new();
    let service = service(&folder, Arc::new(UntilCancelled));
    let (copy, video) = copy_and_video(&folder);
    service.transcribe_in_background(copy, video.clone());
    wait_until("45 %", || {
        service.jobs().status(&video) == Some(CaptionStatus::Transcribing { percent: 45 })
    });

    service.jobs().release(&video);
    assert_eq!(
        service.jobs().status(&video),
        Some(CaptionStatus::Transcribing { percent: 45 })
    );
    // Le créateur annule depuis une autre fenêtre : la transcription se termine, rien n'est gardé.
    service.jobs().cancel(&video);

    wait_until("suivi effacé", || service.jobs().status(&video).is_none());
}

// Lancement de Wouzz : les copies laissées par un arrêt brutal sont effacées, rien d'autre
#[test]
fn leftover_voice_copies_are_deleted_at_launch() {
    let folder = TempFolder::new();
    let (_copy, _writer) = VoiceCopy::create_in(&folder.0, "ancienne").expect("copie");
    let other = folder.0.join("garder.txt");
    std::fs::write(&other, "autre").expect("autre fichier");
    let service = service(&folder, Arc::new(Speaks));

    service.clean_leftover_copies();

    assert!(!folder.0.join("ancienne.pcm").exists());
    assert!(other.exists());
}
