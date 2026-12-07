// Les transcriptions en cours ou terminées, une par vidéo (repérée par son fichier tel qu'il a été
// enregistré). C'est ce que la fenêtre de fin interroge pour afficher « Transcription… 45 % » et pour
// « Annuler ». Rien ici ne dépend de Tauri : l'envoi vers la fenêtre passe par un rappel (`Listener`)
// que l'adaptateur des fenêtres de fin pose au lancement.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use super::domain::caption_cues::srt_path_of;

/// Où en sont les sous-titres d'une vidéo, tel que la fenêtre de fin le montre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum CaptionStatus {
    /// La transcription tourne, ou attend son tour derrière une autre (0 %).
    Transcribing { percent: u8 },
    /// Le `.srt` est écrit à côté de la vidéo.
    Created,
    /// Le créateur a annulé : aucun `.srt`.
    Cancelled,
    /// Aucune parole trouvée : aucun fichier.
    NoSpeech,
    /// La transcription n'a pas abouti.
    Failed,
    /// La voix est transcrite mais le `.srt` n'a pas pu s'écrire (disque plein, dossier refusé).
    WriteFailed,
}

/// Prévenu à chaque changement d'état d'une vidéo.
pub type Listener = Box<dyn Fn(&Path, &CaptionStatus) + Send + Sync>;

struct Job {
    status: CaptionStatus,
    /// Le fichier de la vidéo maintenant : change si le créateur la renomme pendant la transcription.
    current_video: PathBuf,
    cancel: Arc<AtomicBool>,
    /// La fenêtre de fin est fermée : l'entrée s'efface dès que la transcription se termine.
    is_released: bool,
}

#[derive(Default)]
struct Shared {
    jobs: Mutex<HashMap<PathBuf, Job>>,
    listener: Mutex<Option<Listener>>,
}

/// Le registre des transcriptions ; ses copies partagent le même état.
#[derive(Clone, Default)]
pub struct CaptionJobs {
    shared: Arc<Shared>,
}

impl CaptionJobs {
    /// Pose le rappel qui reçoit chaque changement d'état.
    pub fn set_listener(&self, listener: Listener) {
        *lock(&self.shared.listener) = Some(listener);
    }

    /// Une transcription est mise en file pour cette vidéo : « 0 % » jusqu'à son tour. Rend le
    /// drapeau d'arrêt que le transcripteur surveille.
    pub fn begin(&self, video: &Path) -> Arc<AtomicBool> {
        self.begin_as(video, video)
    }

    /// Comme `begin`, pour une vidéo enregistrée sous `video` et déjà renommée en `current`.
    pub fn begin_as(&self, video: &Path, current: &Path) -> Arc<AtomicBool> {
        let cancel = Arc::new(AtomicBool::new(false));
        let status = CaptionStatus::Transcribing { percent: 0 };
        let job = Job {
            status,
            current_video: current.to_path_buf(),
            cancel: Arc::clone(&cancel),
            is_released: false,
        };
        lock(&self.shared.jobs).insert(video.to_path_buf(), job);
        self.notify(video, &status);
        cancel
    }

    /// L'avancement de whisper (0 à 100) ; sans changement visible, personne n'est prévenu.
    pub fn progress(&self, video: &Path, percent: i32) {
        let percent = percent.clamp(0, 100) as u8;
        let status = CaptionStatus::Transcribing { percent };
        if self.change(video, |job| job.status != status && is_running(job), status) {
            self.notify(video, &status);
        }
    }

    /// « Annuler » : le drapeau d'arrêt se lève et l'état passe tout de suite à « annulée ». Faux
    /// quand rien ne tourne pour cette vidéo (déjà terminée ou inconnue).
    pub fn cancel(&self, video: &Path) -> bool {
        let cancelled = self.change(
            video,
            |job| {
                let is_running = is_running(job);
                if is_running {
                    job.cancel.store(true, Ordering::Relaxed);
                }
                is_running
            },
            CaptionStatus::Cancelled,
        );
        if cancelled {
            self.notify(video, &CaptionStatus::Cancelled);
        }
        cancelled
    }

    /// La transcription est terminée : son état final reste lisible tant que la fenêtre est ouverte.
    /// Une annulation déjà annoncée n'est pas écrasée.
    pub fn finish(&self, video: &Path, status: CaptionStatus) {
        let is_released = lock(&self.shared.jobs)
            .get(video)
            .is_some_and(|job| job.is_released);
        if is_released {
            lock(&self.shared.jobs).remove(video);
            return;
        }
        if self.change(video, |job| is_running(job), status) {
            self.notify(video, &status);
        }
    }

    /// Une vidéo sans transcription à faire (aucune voix à copier) : son état final tout de suite,
    /// sans fil ni drapeau d'arrêt. Le rappel est prévenu une fois.
    pub fn settle(&self, video: &Path, status: CaptionStatus) {
        let job = Job {
            status,
            current_video: video.to_path_buf(),
            cancel: Arc::new(AtomicBool::new(false)),
            is_released: false,
        };
        lock(&self.shared.jobs).insert(video.to_path_buf(), job);
        self.notify(video, &status);
    }

    /// La fenêtre de fin est fermée : une transcription en cours continue (le `.srt` viendra à côté
    /// de la vidéo), mais son état n'est plus gardé une fois finie.
    pub fn release(&self, video: &Path) {
        let mut jobs = lock(&self.shared.jobs);
        match jobs.get_mut(video) {
            Some(job) if is_running(job) => job.is_released = true,
            Some(_) => {
                jobs.remove(video);
            }
            None => {}
        }
    }

    /// Le fichier actuel de la vidéo enregistrée sous `recorded` (renommée ou non).
    pub fn current_video(&self, recorded: &Path) -> PathBuf {
        lock(&self.shared.jobs)
            .get(recorded)
            .map_or_else(|| recorded.to_path_buf(), |job| job.current_video.clone())
    }

    /// La vidéo a été renommée de `from` en `to` : une transcription en cours écrira sous le nouveau
    /// nom, et un `.srt` déjà écrit suit la vidéo. Un `.srt` du même nom déjà là n'est jamais écrasé.
    pub fn video_renamed(&self, recorded: &Path, from: &Path, to: &Path) {
        if let Some(job) = lock(&self.shared.jobs).get_mut(recorded) {
            job.current_video = to.to_path_buf();
        }
        move_srt(from, to);
    }

    /// L'état de la vidéo ; `None` si aucune transcription ne la concerne.
    pub fn status(&self, video: &Path) -> Option<CaptionStatus> {
        lock(&self.shared.jobs).get(video).map(|job| job.status)
    }

    /// Applique `status` si `allowed` accepte l'entrée ; vrai si l'état a changé.
    fn change(
        &self,
        video: &Path,
        allowed: impl FnOnce(&mut Job) -> bool,
        status: CaptionStatus,
    ) -> bool {
        let mut jobs = lock(&self.shared.jobs);
        let Some(job) = jobs.get_mut(video) else {
            return false;
        };
        if !allowed(job) {
            return false;
        }
        job.status = status;
        true
    }

    /// Hors du verrou des entrées : le rappel peut rappeler le registre sans se bloquer.
    fn notify(&self, video: &Path, status: &CaptionStatus) {
        if let Some(listener) = lock(&self.shared.listener).as_ref() {
            listener(video, status);
        }
    }
}

/// Déplace le `.srt` de `from` vers `to` (deux vidéos) s'il existe et que la place est libre.
/// Rend vrai s'il a été déplacé. Un échec laisse le `.srt` où il est : la vidéo n'est pas touchée.
pub fn move_srt(from: &Path, to: &Path) -> bool {
    let (source, target) = (srt_path_of(from), srt_path_of(to));
    if source == target || !source.is_file() || target.exists() {
        return false;
    }
    std::fs::rename(&source, &target).is_ok()
}

fn is_running(job: &Job) -> bool {
    matches!(job.status, CaptionStatus::Transcribing { .. })
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settle_gives_the_final_state_without_a_transcription() {
        let jobs = CaptionJobs::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        jobs.set_listener(Box::new(move |_, status| lock(&sink).push(*status)));
        let video = Path::new("video.mp4");

        jobs.settle(video, CaptionStatus::NoSpeech);

        assert_eq!(jobs.status(video), Some(CaptionStatus::NoSpeech));
        assert_eq!(*lock(&seen), vec![CaptionStatus::NoSpeech]);
        assert!(
            !jobs.cancel(video),
            "rien ne tourne : pas d'annulation possible"
        );
    }
}
