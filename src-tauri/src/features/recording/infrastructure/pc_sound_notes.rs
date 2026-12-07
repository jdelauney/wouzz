// Quelles vidéos portent le son du PC ? La fenêtre de fin le demande quand le créateur veut générer
// des sous-titres après coup : la piste son est alors transcrite en entier, son du PC compris, et la
// proposition l'en prévient. Le son du PC est annoncé au démarrage de chaque enregistrement ; à
// l'arrêt, la vidéo qui s'ouvre en prend note. Rien ici ne dépend de Tauri.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone, Default)]
pub struct PcSoundNotes {
    /// Le son du PC de l'enregistrement en cours (ou du dernier).
    is_recorded: Arc<AtomicBool>,
    /// Les fenêtres de fin dont la vidéo porte le son du PC.
    videos: Arc<Mutex<HashSet<u32>>>,
}

impl PcSoundNotes {
    /// Le démarrage d'un enregistrement dit s'il porte le son du PC.
    pub fn announce(&self, is_recorded: bool) {
        self.is_recorded.store(is_recorded, Ordering::Relaxed);
    }

    /// L'enregistrement s'arrête : la vidéo de cette fenêtre garde ce qui a été annoncé.
    pub fn note_video(&self, window: u32) {
        if self.is_recorded.load(Ordering::Relaxed) {
            self.videos().insert(window);
        }
    }

    /// Le son du PC a-t-il été enregistré avec cette vidéo ?
    pub fn has_pc_sound(&self, window: u32) -> bool {
        self.videos().contains(&window)
    }

    /// La fenêtre est fermée : on l'oublie.
    pub fn forget(&self, window: u32) {
        self.videos().remove(&window);
    }

    fn videos(&self) -> std::sync::MutexGuard<'_, HashSet<u32>> {
        self.videos.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_video_keeps_the_pc_sound_announced_when_it_was_recorded() {
        let notes = PcSoundNotes::default();
        notes.announce(true);
        notes.note_video(1);
        // Un enregistrement suivant, sans le son du PC, ne change pas la première vidéo.
        notes.announce(false);
        notes.note_video(2);

        assert!(notes.has_pc_sound(1));
        assert!(!notes.has_pc_sound(2));
        notes.forget(1);
        assert!(!notes.has_pc_sound(1));
    }
}
