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

use domain::caption_cues::{CaptionCues, Segment};
use infrastructure::voice_copy::{VoiceCopy, VoiceCopyWriter};
use infrastructure::whisper_transcriber::WhisperTranscriber;

pub mod domain {
    pub mod caption_cues;
}

pub mod infrastructure {
    pub mod voice_copy;
    pub mod whisper_transcriber;
}

/// Le modèle de transcription (famille « small », quantifié) : un seul, posé dans
/// `%LOCALAPPDATA%\Wouzz\models\` (son téléchargement par Wouzz vient avec T39).
pub const MODEL_FILE_NAME: &str = "ggml-small-q5_1.bin";

/// Ce qui peut empêcher une transcription d'aboutir. Le détail va au journal, jamais au créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscribeError {
    Failed,
    Cancelled,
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
        }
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
    pub fn transcribe_in_background(&self, copy: VoiceCopy, video: PathBuf) {
        let service = self.clone();
        thread::spawn(move || {
            let _turn = service.queue.lock().unwrap_or_else(PoisonError::into_inner);
            let control = TranscriptionControl::none();
            if write_captions(service.transcriber.as_ref(), &copy, &video, control).is_err() {
                eprintln!("sous-titres : transcription sans résultat");
            }
        });
    }
}

/// Transcrit la copie de la voix et écrit `<vidéo>.srt` à côté de la vidéo. La copie est effacée
/// dans tous les cas (réussite, silence, échec). Sans réplique, aucun fichier.
pub fn write_captions(
    transcriber: &dyn Transcriber,
    copy: &VoiceCopy,
    video: &Path,
    control: TranscriptionControl,
) -> Result<CaptionOutcome, TranscribeError> {
    let outcome = transcribe_copy(transcriber, copy, control).and_then(|cues| {
        if cues.is_empty() {
            return Ok(CaptionOutcome::NoSpeech);
        }
        let target = video.with_extension("srt");
        write_srt(&target, &cues.to_srt()).map_err(|_| TranscribeError::Failed)?;
        Ok(CaptionOutcome::Written(target))
    });
    copy.delete();
    outcome
}

fn transcribe_copy(
    transcriber: &dyn Transcriber,
    copy: &VoiceCopy,
    control: TranscriptionControl,
) -> Result<CaptionCues, TranscribeError> {
    let voice = copy.read_samples().map_err(|_| TranscribeError::Failed)?;
    let segments = transcriber.transcribe(&voice, control)?;
    Ok(CaptionCues::from_segments(&segments))
}

/// Écrit dans un fichier voisin puis le renomme : jamais de `.srt` à moitié écrit.
fn write_srt(target: &Path, text: &str) -> io::Result<()> {
    let temp = target.with_extension("srt.tmp");
    let result = fs::write(&temp, text).and_then(|()| fs::rename(&temp, target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// `%LOCALAPPDATA%\Wouzz\models` ; sans cette variable (cas rare), le dossier temporaire.
fn models_folder() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Wouzz").join("models")
}

/// Un nom unique pour la copie de cet enregistrement : processus et instant.
fn copy_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    format!("{}-{millis}", std::process::id())
}
