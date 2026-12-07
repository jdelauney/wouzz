// Générer les sous-titres d'une vidéo qui n'a pas de `.srt` (US-013, T44) : la voix n'a pas été copiée
// pendant l'enregistrement, on la relit dans la piste son de la vidéo, puis on suit le même circuit que
// US-012 (file d'attente, avancement, annulation, « Aucune parole détectée », écriture du `.srt`).
// Attention : la piste son porte aussi le son du PC s'il a été enregistré, il est donc transcrit avec
// la voix ; la fenêtre de proposition (`captions_prompt_window`) en prévient le créateur.

use std::path::Path;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use super::domain::caption_cues::CaptionCues;
use super::infrastructure::video_sound::{SoundError, read_voice};
use super::jobs::CaptionStatus;
use super::{
    CaptionOutcome, CaptionService, TranscribeError, TranscriptionControl, status_of, write_cues,
};

/// Moins d'une seconde de son (16 kHz) : rien à transcrire, whisper n'est pas appelé.
const MIN_VOICE_SAMPLES: usize = 16_000;

impl CaptionService {
    /// Transcrit la piste son de `current` (la vidéo enregistrée sous `recorded`, peut-être renommée
    /// depuis) et écrit son `.srt`. Bloque jusqu'à la fin : à appeler hors du fil principal. L'état
    /// (« Transcription… », puis le résultat) est suivi par la fenêtre de fin comme une transcription
    /// de l'enregistrement. Rend l'état final.
    pub fn generate_from_video(&self, recorded: &Path, current: &Path) -> CaptionStatus {
        let cancel = self.jobs.begin_as(recorded, current);
        let _turn = self.queue.lock().unwrap_or_else(PoisonError::into_inner);
        let control = self.control(recorded, cancel);
        let outcome = self.transcribe_video(recorded, current, control);
        let status = status_of(&outcome);
        self.jobs.finish(recorded, status);
        status
    }

    fn transcribe_video(
        &self,
        recorded: &Path,
        current: &Path,
        control: TranscriptionControl,
    ) -> Result<CaptionOutcome, TranscribeError> {
        let cancel = control.cancel.clone();
        if cancel.load(Ordering::Relaxed) {
            return Err(TranscribeError::Cancelled);
        }
        let voice = read_voice(current, &cancel).map_err(|error| match error {
            SoundError::Cancelled => TranscribeError::Cancelled,
            SoundError::Unreadable => TranscribeError::Failed,
        })?;
        if voice.len() < MIN_VOICE_SAMPLES {
            return Ok(CaptionOutcome::NoSpeech);
        }
        let segments = self.transcriber.transcribe(&voice, control)?;
        let cues = CaptionCues::from_segments(&segments);
        write_cues(&cues, &|| self.jobs.current_video(recorded), &cancel)
    }
}
