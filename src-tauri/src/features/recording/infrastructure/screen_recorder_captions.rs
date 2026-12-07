// Les sous-titres et la bulle caméra d'une vidéo (US-013) : copie de la voix au démarrage, transcription
// et trace de la bulle à l'arrêt. Ce sont des méthodes de `ScreenRecorder`, rangées ici pour que
// `screen_recorder.rs` reste court.

use super::audio_start::AudioStart;
use super::screen_recorder::ScreenRecorder;
use crate::features::captions::infrastructure::voice_copy::VoiceCopy;

impl ScreenRecorder {
    /// Case « Sous-titres » cochée : la voix est aussi copiée, avant le mélange avec le son du PC.
    /// Sans piste de voix (« Enregistrer sans voix »), rien à copier.
    pub(super) fn attach_voice_copy(&self, audio: &mut AudioStart) -> Option<VoiceCopy> {
        let link = audio.link.as_mut()?;
        let (copy, writer) = self.captions.begin_copy()?;
        link.copy = Some(writer);
        Some(copy)
    }

    /// La vidéo est finalisée : sa trace de la bulle est gardée pour la version sous-titrée.
    pub(super) fn keep_bubble_trace(&mut self) {
        if let Some((video, trace)) = self.trace.take() {
            let noted = trace
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            self.bubble.traces.keep(video, noted.clone());
        }
    }

    /// La vidéo est finalisée : la transcription part sur un fil à part, sans la retarder.
    pub(super) fn start_captions(&mut self) {
        if let Some((copy, video)) = self.pending_captions.take() {
            self.captions.transcribe_in_background(copy, video);
        }
    }

    /// La vidéo n'a pas pu être finalisée : pas de sous-titres, et la copie de la voix s'efface.
    pub(super) fn drop_captions(&mut self) {
        if let Some((copy, _)) = self.pending_captions.take() {
            copy.delete();
        }
    }
}
