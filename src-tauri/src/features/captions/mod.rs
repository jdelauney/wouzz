// Sous-titres : après l'arrêt d'un enregistrement, la voix du créateur (copie prise pendant
// l'enregistrement) est transcrite en français sur le PC, puis écrite en `<nom de la vidéo>.srt` à
// côté de la vidéo. La vidéo est déjà finalisée : la transcription tourne sur un fil à part.
// `Transcriber` est le port de la transcription ; `WhisperTranscriber` est son adaptateur.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use domain::caption_cues::{CaptionCues, Segment, srt_path_of};
use infrastructure::model_download::delete_leftover_part;
use infrastructure::subtitled_files::clean_leftover_parts;
use infrastructure::voice_copy::{VoiceCopy, VoiceCopyWriter};
use infrastructure::whisper_transcriber::WhisperTranscriber;
use jobs::{CaptionJobs, CaptionStatus, move_srt};

use crate::features::recording::infrastructure::system_context::videos_folder;
use crate::features::recording::infrastructure::video_folder::wouzz_folder;

pub mod editing_session;
mod generate;
pub mod jobs;
pub mod subtitled_versions;

pub mod domain {
    pub mod burn_layout;
    pub mod burn_timeline;
    pub mod caption_cues;
    pub mod caption_edit;
    pub mod srt_reader;
    pub mod subtitled_name;
}

pub mod infrastructure {
    pub mod caption_origin_store;
    pub mod caption_painter;
    pub mod captions_editor_outcomes;
    pub mod captions_editor_window;
    pub mod captions_prompt_window;
    pub mod file_flags;
    pub mod media_session;
    pub mod memory_budget;
    pub mod model_commands;
    pub mod model_download;
    pub mod model_window;
    pub mod sha256;
    pub mod srt_file;
    pub mod subtitled_files;
    pub mod subtitled_video;
    pub mod video_reader;
    pub mod video_sound;
    pub mod voice_copy;
    pub mod whisper_transcriber;
    pub mod winhttp_source;
}

/// Le modèle de transcription (famille « small », quantifié) : un seul, posé dans
/// `%LOCALAPPDATA%\Wouzz\models\` (téléchargé par Wouzz à la première coche).
pub const MODEL_FILE_NAME: &str = "ggml-small-q5_1.bin";

/// Ce qui peut empêcher une transcription d'aboutir. Le détail va au journal, jamais au créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscribeError {
    Failed,
    Cancelled,
    /// La transcription a abouti mais le `.srt` n'a pas pu s'écrire (disque plein, accès refusé).
    CannotWrite,
}

/// Ce qu'on donne au transcripteur : de quoi demander l'arrêt, et où dire l'avancement (0 à 100).
pub struct TranscriptionControl {
    pub cancel: Arc<AtomicBool>,
    pub progress: Box<dyn FnMut(i32) + Send>,
}

impl TranscriptionControl {
    /// Sans suivi ni arrêt : pour un appelant qui n'en a pas besoin.
    pub fn none() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            progress: Box::new(|_| {}),
        }
    }
}

/// Transcrit une voix (16 kHz mono) en segments de parole datés sur l'horloge de la vidéo.
pub trait Transcriber: Send + Sync {
    fn transcribe(
        &self,
        voice: &[f32],
        control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError>;
}

/// Ce que donne une transcription terminée.
#[derive(Debug, PartialEq, Eq)]
pub enum CaptionOutcome {
    /// Le fichier `.srt` est écrit, à ce chemin.
    Written(PathBuf),
    /// Aucune réplique : aucun fichier n'est créé.
    NoSpeech,
}

/// La case « Sous-titres » : en mémoire, partagée entre le menu de l'icône et l'enregistreur.
#[derive(Clone, Debug, Default)]
pub struct CaptionOption {
    is_enabled: Arc<AtomicBool>,
}

impl CaptionOption {
    /// `is_enabled` : la valeur gardée dans les réglages au lancement.
    pub fn new(is_enabled: bool) -> Self {
        Self {
            is_enabled: Arc::new(AtomicBool::new(is_enabled)),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.is_enabled.load(Ordering::Relaxed)
    }

    /// Pose la case à cette valeur (le téléchargement du modèle l'allume une fois réussi).
    pub fn set(&self, is_enabled: bool) {
        self.is_enabled.store(is_enabled, Ordering::Relaxed);
    }

    /// Inverse la case d'un seul geste et rend le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.is_enabled.fetch_xor(true, Ordering::Relaxed)
    }
}

/// Le cas d'usage : prépare la copie de la voix au démarrage, lance la transcription à l'arrêt.
#[derive(Clone)]
pub struct CaptionService {
    option: CaptionOption,
    model: PathBuf,
    copy_folder: PathBuf,
    transcriber: Arc<dyn Transcriber>,
    /// Une transcription à la fois : la suivante attend son tour.
    queue: Arc<Mutex<()>>,
    /// L'état de chaque transcription, lu par la fenêtre de fin.
    jobs: CaptionJobs,
}

impl CaptionService {
    pub fn new(
        option: CaptionOption,
        model: PathBuf,
        copy_folder: PathBuf,
        transcriber: Arc<dyn Transcriber>,
    ) -> Self {
        Self {
            option,
            model,
            copy_folder,
            transcriber,
            queue: Arc::new(Mutex::new(())),
            jobs: CaptionJobs::default(),
        }
    }

    /// Les transcriptions en cours et leur état.
    pub fn jobs(&self) -> &CaptionJobs {
        &self.jobs
    }

    /// Au lancement : efface les copies de voix laissées par un arrêt brutal de Wouzz (une seule
    /// instance tourne à la fois, aucune n'est en cours d'écriture).
    pub fn clean_leftover_copies(&self) {
        VoiceCopy::delete_leftovers(&self.copy_folder);
        delete_leftover_part(&models_folder());
        // Les `.part` d'une version sous-titrée interrompue, dans le dossier des vidéos de Wouzz.
        if let Some(root) = videos_folder() {
            clean_leftover_parts(&wouzz_folder(&root));
        }
    }

    /// La case « Sous-titres » est cochée (lue au démarrage de chaque enregistrement).
    pub fn is_enabled(&self) -> bool {
        self.option.is_enabled()
    }

    /// Le service de Wouzz : whisper, le modèle dans `%LOCALAPPDATA%\Wouzz\models\`.
    pub fn for_app(option: CaptionOption) -> Self {
        let model = models_folder().join(MODEL_FILE_NAME);
        let transcriber = Arc::new(WhisperTranscriber::new(model.clone()));
        Self::new(option, model, VoiceCopy::default_folder(), transcriber)
    }

    /// Lue au démarrage de chaque enregistrement. Case décochée ou modèle absent : aucune copie.
    pub fn begin_copy(&self) -> Option<(VoiceCopy, VoiceCopyWriter)> {
        if !self.option.is_enabled() || !self.model.is_file() {
            return None;
        }
        match VoiceCopy::create_in(&self.copy_folder, &copy_id()) {
            Ok(created) => Some(created),
            Err(_) => {
                eprintln!("sous-titres : copie de la voix impossible");
                None
            }
        }
    }

    /// L'enregistrement est arrêté et la vidéo finalisée : la transcription part sur un fil à part.
    /// La fenêtre de fin voit tout de suite « Transcription… 0 % » ; une autre transcription en
    /// cours fait attendre celle-ci.
    pub fn transcribe_in_background(&self, copy: VoiceCopy, video: PathBuf) {
        let service = self.clone();
        let cancel = self.jobs.begin(&video);
        thread::spawn(move || {
            let _turn = service.queue.lock().unwrap_or_else(PoisonError::into_inner);
            let control = service.control(&video, cancel);
            let current = || service.jobs.current_video(&video);
            let outcome =
                write_captions_following(service.transcriber.as_ref(), &copy, control, &current);
            service.jobs.finish(&video, status_of(&outcome));
        });
    }

    /// Les rappels donnés au transcripteur : l'avancement va au registre, l'arrêt vient de lui.
    fn control(&self, video: &Path, cancel: Arc<AtomicBool>) -> TranscriptionControl {
        let (jobs, video) = (self.jobs.clone(), video.to_path_buf());
        TranscriptionControl {
            cancel,
            progress: Box::new(move |percent| jobs.progress(&video, percent)),
        }
    }
}

/// L'état final montré au créateur. Le détail d'un échec est déjà au journal.
fn status_of(outcome: &Result<CaptionOutcome, TranscribeError>) -> CaptionStatus {
    match outcome {
        Ok(CaptionOutcome::Written(_)) => CaptionStatus::Created,
        Ok(CaptionOutcome::NoSpeech) => CaptionStatus::NoSpeech,
        Err(TranscribeError::Cancelled) => CaptionStatus::Cancelled,
        Err(TranscribeError::Failed) => CaptionStatus::Failed,
        Err(TranscribeError::CannotWrite) => CaptionStatus::WriteFailed,
    }
}

/// Transcrit la copie de la voix et écrit `<vidéo>.srt` à côté de la vidéo. La copie est effacée
/// dans tous les cas (réussite, silence, échec, annulation). Sans réplique, ou annulée, aucun fichier.
pub fn write_captions(
    transcriber: &dyn Transcriber,
    copy: &VoiceCopy,
    video: &Path,
    control: TranscriptionControl,
) -> Result<CaptionOutcome, TranscribeError> {
    write_captions_following(transcriber, copy, control, &|| video.to_path_buf())
}

/// Comme `write_captions`, mais le nom de la vidéo est relu au moment d'écrire (`current_video`) :
/// renommée pendant la transcription, la vidéo reçoit son `.srt` sous son nouveau nom.
pub fn write_captions_following(
    transcriber: &dyn Transcriber,
    copy: &VoiceCopy,
    control: TranscriptionControl,
    current_video: &dyn Fn() -> PathBuf,
) -> Result<CaptionOutcome, TranscribeError> {
    let cancel = Arc::clone(&control.cancel);
    let outcome = transcribe_copy(transcriber, copy, control)
        .and_then(|cues| write_cues(&cues, current_video, &cancel));
    copy.delete();
    outcome
}

/// Écrit le `.srt` des répliques, sauf sans parole ou si le créateur a annulé entre-temps. Annulé
/// pendant l'écriture, le `.srt` écrit est effacé : l'état affiché et le disque restent d'accord.
fn write_cues(
    cues: &CaptionCues,
    current_video: &dyn Fn() -> PathBuf,
    cancel: &AtomicBool,
) -> Result<CaptionOutcome, TranscribeError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(TranscribeError::Cancelled);
    }
    if cues.is_empty() {
        return Ok(CaptionOutcome::NoSpeech);
    }
    let written_for = current_video();
    let target = srt_path_of(&written_for);
    write_srt(&target, &cues.to_srt()).map_err(|_| TranscribeError::CannotWrite)?;
    // Renommée pendant l'écriture : le renommage n'a pas vu ce fichier, c'est ici qu'il suit la vidéo.
    let now = current_video();
    if cancel.load(Ordering::Relaxed) {
        if fs::remove_file(&target).is_err() {
            eprintln!("sous-titres : fichier annulé non effacé");
        }
        return Err(TranscribeError::Cancelled);
    }
    if now != written_for && move_srt(&written_for, &now) {
        return Ok(CaptionOutcome::Written(srt_path_of(&now)));
    }
    Ok(CaptionOutcome::Written(target))
}

/// Annulée pendant l'attente de son tour : rien n'est lu ni transcrit.
fn transcribe_copy(
    transcriber: &dyn Transcriber,
    copy: &VoiceCopy,
    control: TranscriptionControl,
) -> Result<CaptionCues, TranscribeError> {
    if control.cancel.load(Ordering::Relaxed) {
        return Err(TranscribeError::Cancelled);
    }
    let voice = copy.read_samples().map_err(|_| TranscribeError::Failed)?;
    let segments = transcriber.transcribe(&voice, control)?;
    Ok(CaptionCues::from_segments(&segments))
}

/// Écrit dans un fichier voisin puis le renomme : jamais de `.srt` à moitié écrit. Un `.srt` déjà
/// présent sous ce nom n'est jamais écrasé (comme `move_srt`) : l'écriture échoue.
fn write_srt(target: &Path, text: &str) -> io::Result<()> {
    if target.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "un .srt de ce nom existe déjà",
        ));
    }
    let temp = target.with_extension("srt.tmp");
    let result = fs::write(&temp, text).and_then(|()| fs::rename(&temp, target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// `%LOCALAPPDATA%\Wouzz` ; sans cette variable (cas rare), le dossier temporaire.
pub fn local_data_folder() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Wouzz")
}

/// `%LOCALAPPDATA%\Wouzz\models`.
pub fn models_folder() -> PathBuf {
    local_data_folder().join("models")
}

/// Un nom unique pour la copie de cet enregistrement : processus et instant.
fn copy_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    format!("{}-{millis}", std::process::id())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// Un dossier temporaire propre à ce test (jamais le dossier du vrai modèle).
    fn test_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("wouzz-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("dossier de test");
        folder
    }

    fn one_cue() -> CaptionCues {
        CaptionCues::from_segments(&[Segment {
            start_ms: 0,
            end_ms: 2_000,
            text: "Bonjour".to_string(),
        }])
    }

    #[test]
    fn cancel_during_the_write_removes_the_srt() {
        let video = test_folder("annule-pendant-ecriture").join("video.mp4");
        let cancel = AtomicBool::new(false);
        // Le nom de la vidéo est relu deux fois : la seconde lecture a lieu après l'écriture.
        let reads = Cell::new(0);
        let current_video = || {
            reads.set(reads.get() + 1);
            if reads.get() == 2 {
                cancel.store(true, Ordering::Relaxed);
            }
            video.clone()
        };

        let result = write_cues(&one_cue(), &current_video, &cancel);

        assert_eq!(result, Err(TranscribeError::Cancelled));
        assert!(
            !srt_path_of(&video).exists(),
            "le .srt annulé ne doit pas rester"
        );
    }

    #[test]
    fn existing_srt_under_the_target_name_is_never_overwritten() {
        let video = test_folder("srt-deja-la").join("video.mp4");
        let existing = srt_path_of(&video);
        fs::write(&existing, "ancien").expect("ancien .srt");
        let cancel = AtomicBool::new(false);

        let result = write_cues(&one_cue(), &|| video.clone(), &cancel);

        assert_eq!(result, Err(TranscribeError::CannotWrite));
        assert_eq!(fs::read_to_string(&existing).expect("lecture"), "ancien");
    }
}
