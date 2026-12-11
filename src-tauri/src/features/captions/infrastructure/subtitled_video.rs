// Crée la version sous-titrée d'une vidéo : l'original est lu image par image (Media Foundation), la
// réplique du `.srt` en cours est dessinée sur l'image, puis tout est réencodé par l'encodeur de
// l'enregistrement (même définition, même débit, mêmes instants d'image, son recopié). L'original n'est
// jamais ouvert en écriture. Le résultat s'écrit dans un fichier caché `.<nom>.part`, renommé à la fin :
// aucun fichier à moitié écrit sous le nom final, et jamais d'écrasement d'un fichier existant.
//
// Le travail est long (une vidéo de 8 minutes se réencode en plusieurs minutes) : l'appelant le lance
// sur un fil à part.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use windows_capture::encoder::VideoEncoder;

use super::caption_painter::CaptionPainter;
use super::file_flags::set_hidden;
use super::memory_budget::MemoryBudget;
use super::srt_file::read_srt_bytes;
use super::subtitled_files::disk_or_encoder_error;
use super::video_reader::{Decoded, VideoReader};
use crate::features::camera::domain::bubble_trace::BubbleTrace;
use crate::features::captions::domain::burn_timeline::{cue_index_for_frame, milliseconds_since};
use crate::features::captions::domain::caption_cues::{Cue, srt_path_of};
use crate::features::captions::domain::srt_reader::SrtReader;
use crate::features::captions::domain::subtitled_name::SubtitledName;
use crate::features::recording::finish::MoveRefused;
use crate::features::recording::infrastructure::video_encoding::create_encoder;
use crate::features::recording::infrastructure::video_move::move_without_replacing;
use crate::features::settings::domain::caption_style::CaptionStyle;

// Le nettoyage des `.part` est dans `subtitled_files.rs` ; réexporté ici, là où on le cherchait.
pub use super::subtitled_files::clean_leftover_parts;

/// Le renommage final peut buter sur un antivirus ou un indexeur qui regarde le fichier neuf.
const RENAME_ATTEMPTS: u32 = 20;
const RENAME_WAIT: Duration = Duration::from_millis(500);

/// Ce qui empêche de créer la version sous-titrée. Le détail technique va au journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitledError {
    /// Le `.srt` manque, est vide ou ne se lit pas.
    NoCaptions,
    /// La vidéo d'origine ne se lit pas.
    CannotRead,
    /// L'encodeur a refusé la vidéo.
    CannotEncode,
    /// Le fichier n'a pas pu s'écrire (disque plein, dossier refusé).
    CannotWrite,
    /// Le créateur a annulé (bouton « Annuler » ou fenêtre de fin fermée).
    Cancelled,
}

impl SubtitledError {
    /// Le message du créateur : sans chemin ni code d'erreur, avec une piste.
    pub fn message(self) -> &'static str {
        match self {
            Self::NoCaptions => {
                "Le fichier de sous-titres est introuvable ou vide. Vérifiez le fichier .srt à côté de la vidéo."
            }
            Self::CannotRead => {
                "Wouzz n'a pas pu lire la vidéo. Vérifiez qu'elle est toujours dans son dossier."
            }
            Self::CannotEncode => {
                "La version sous-titrée n'a pas pu être créée. La vidéo est intacte."
            }
            Self::CannotWrite => {
                "La version sous-titrée n'a pas pu être écrite (place sur le disque ?). La vidéo est intacte."
            }
            Self::Cancelled => "Création de la version sous-titrée annulée. La vidéo est intacte.",
        }
    }
}

/// Ce qu'on donne à la création : de quoi demander l'arrêt, et où dire l'avancement (0 à 100).
pub struct SubtitledControl {
    pub cancel: Arc<AtomicBool>,
    pub progress: Box<dyn FnMut(u8) + Send>,
}

impl SubtitledControl {
    /// Sans suivi ni arrêt : pour un appelant qui n'en a pas besoin.
    pub fn none() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            progress: Box::new(|_| {}),
        }
    }
}

/// Crée `<nom> (sous-titres).mp4` à côté de `video`, avec le `.srt` qui est sur le disque. Rend le
/// fichier créé.
pub fn create_subtitled_video(video: &Path) -> Result<PathBuf, SubtitledError> {
    create_subtitled_video_with(video, SubtitledControl::none())
}

/// Comme `create_subtitled_video`, avec l'avancement et l'arrêt. Annulée ou en échec, la création
/// efface son fichier de travail : aucun fichier à moitié écrit, l'original n'est jamais touché.
pub fn create_subtitled_video_with(
    video: &Path,
    control: SubtitledControl,
) -> Result<PathBuf, SubtitledError> {
    create_subtitled_video_avoiding(video, control, &BubbleTrace::default())
}

/// Comme `create_subtitled_video_with`, et les répliques évitent la bulle caméra là où `bubble` dit
/// qu'elle était à chaque instant de la vidéo.
pub fn create_subtitled_video_avoiding(
    video: &Path,
    control: SubtitledControl,
    bubble: &BubbleTrace,
) -> Result<PathBuf, SubtitledError> {
    create_subtitled_video_styled(video, control, bubble, &CaptionStyle::default())
}

/// Comme `create_subtitled_video_avoiding`, avec le style des sous-titres choisi dans les réglages
/// (police, taille, couleur du texte, couleur et opacité du fond).
pub fn create_subtitled_video_styled(
    video: &Path,
    mut control: SubtitledControl,
    bubble: &BubbleTrace,
    style: &CaptionStyle,
) -> Result<PathBuf, SubtitledError> {
    let cues = read_cues(video)?;
    let (target, part) = target_and_part(video)?;
    let job = Job {
        part: &part,
        cues: &cues,
        bubble,
        style,
    };
    let burned = burn_into(video, &job, &mut control);
    let published = burned.and_then(|()| publish(&part, &target, &control.cancel));
    if published.is_err() {
        let _ = fs::remove_file(&part);
    }
    published.map(|()| target)
}

fn read_cues(video: &Path) -> Result<Vec<Cue>, SubtitledError> {
    // Un `.srt` trop gros (plus de 2 Mo) est traité comme illisible : aucune version n'est créée.
    let bytes = read_srt_bytes(&srt_path_of(video)).map_err(|_| SubtitledError::NoCaptions)?;
    let cues = SrtReader::read_bytes(&bytes);
    if cues.is_empty() {
        return Err(SubtitledError::NoCaptions);
    }
    Ok(cues)
}

/// Le nom final (jamais un fichier existant) et le fichier de travail caché, dans le dossier de la vidéo.
fn target_and_part(video: &Path) -> Result<(PathBuf, PathBuf), SubtitledError> {
    let folder = video.parent().ok_or(SubtitledError::CannotWrite)?;
    let stem = video
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .ok_or(SubtitledError::CannotRead)?;
    let name = SubtitledName::free_name(&stem, &|candidate| folder.join(candidate).exists());
    let part = folder.join(format!(".{name}.part"));
    // Un reste d'un arrêt brutal ne doit pas empêcher la création.
    let _ = fs::remove_file(&part);
    Ok((folder.join(name), part))
}

/// Ce qu'on réencode : le fichier de travail, les répliques et la place de la bulle.
struct Job<'a> {
    part: &'a Path,
    cues: &'a [Cue],
    bubble: &'a BubbleTrace,
    style: &'a CaptionStyle,
}

fn burn_into(
    video: &Path,
    job: &Job,
    control: &mut SubtitledControl,
) -> Result<(), SubtitledError> {
    let mut reader = VideoReader::open(video).map_err(|error| {
        log_failure(&format!("lecture : {}", error.0));
        SubtitledError::CannotRead
    })?;
    let mut burner = Burner::start(job, &reader, control)?;
    while let Some(decoded) = reader.read_next().map_err(|error| {
        log_failure(&format!("lecture : {}", error.0));
        SubtitledError::CannotRead
    })? {
        burner
            .handle(decoded)
            .map_err(|error| disk_or_encoder_error(error, job.part))?;
    }
    burner.check_not_cancelled()?;
    burner.encoder.finish().map_err(|error| {
        log_failure(&format!("fin du fichier : {error}"));
        SubtitledError::CannotWrite
    })
}

/// Ce qui transforme chaque élément lu en élément écrit.
struct Burner<'a> {
    encoder: VideoEncoder,
    painter: CaptionPainter,
    cues: &'a [Cue],
    /// Où était la bulle caméra à chaque instant de la vidéo.
    bubble: &'a BubbleTrace,
    budget: MemoryBudget,
    /// Durée de la vidéo (centaines de nanosecondes) ; 0 si le fichier ne l'annonce pas.
    duration: i64,
    /// Horodatage de la première image lue : le zéro des répliques (`None` tant qu'aucune image).
    origin: Option<i64>,
    control: &'a mut SubtitledControl,
}

impl<'a> Burner<'a> {
    /// Crée l'encodeur du fichier de travail, caché tant que la création n'est pas finie.
    fn start(
        job: &Job<'a>,
        reader: &VideoReader,
        control: &'a mut SubtitledControl,
    ) -> Result<Self, SubtitledError> {
        let encoder =
            create_encoder(job.part, reader.size, reader.has_sound()).map_err(|error| {
                log_failure(&format!("encodeur : {error}"));
                disk_or_encoder_error(SubtitledError::CannotEncode, job.part)
            })?;
        set_hidden(job.part, true);
        Ok(Self {
            encoder,
            painter: CaptionPainter::new(reader.size, job.style),
            cues: job.cues,
            bubble: job.bubble,
            budget: MemoryBudget::start(),
            duration: reader.duration,
            origin: None,
            control,
        })
    }

    fn handle(&mut self, decoded: Decoded) -> Result<(), SubtitledError> {
        self.check_not_cancelled()?;
        // Le décodage va plus vite que l'encodage : sans frein, les images attendraient en mémoire.
        if !self.budget.wait_for_room() {
            log_failure("l'encodeur ne suit plus");
            return Err(SubtitledError::CannotEncode);
        }
        let sent = match decoded {
            Decoded::Image {
                timestamp,
                mut pixels,
            } => {
                (self.control.progress)(percent_of(timestamp, self.duration));
                self.burn(&mut pixels, timestamp);
                self.encoder.send_frame_buffer(&pixels, timestamp)
            }
            Decoded::Sound(bytes) => self.encoder.send_audio_buffer(&bytes, 0),
        };
        sent.map_err(|error| {
            log_failure(&format!("envoi à l'encodeur : {error}"));
            SubtitledError::CannotEncode
        })
    }

    fn check_not_cancelled(&self) -> Result<(), SubtitledError> {
        if self.control.cancel.load(Ordering::Relaxed) {
            return Err(SubtitledError::Cancelled);
        }
        Ok(())
    }

    /// Écrit la réplique de cet instant, s'il y en a une. Le zéro est la première image lue, comme celui
    /// de l'encodeur qui écrit l'image : sans lui, le texte suivrait un autre zéro que la vidéo.
    fn burn(&mut self, pixels: &mut [u8], timestamp: i64) {
        let origin = *self.origin.get_or_insert(timestamp);
        if let Some(index) = cue_index_for_frame(self.cues, origin, timestamp) {
            let bubble = self.bubble.at(milliseconds_since(origin, timestamp));
            self.painter
                .paint(pixels, index, &self.cues[index].lines, bubble);
        }
    }
}

/// Où en est la lecture (0 à 99) : 100 n'est dit que par la fin de la création. Durée inconnue : 0.
fn percent_of(timestamp: i64, duration: i64) -> u8 {
    if duration <= 0 {
        return 0;
    }
    (timestamp.max(0).saturating_mul(100) / duration).clamp(0, 99) as u8
}

/// Le fichier de travail devient la version sous-titrée, sans écraser personne. Annulée à la dernière
/// seconde, elle ne publie rien.
fn publish(part: &Path, target: &Path, cancel: &AtomicBool) -> Result<(), SubtitledError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(SubtitledError::Cancelled);
    }
    set_hidden(part, false);
    for attempt in 1..=RENAME_ATTEMPTS {
        match move_without_replacing(part, target) {
            Ok(()) => return Ok(()),
            Err(MoveRefused::InUse) if attempt < RENAME_ATTEMPTS => thread::sleep(RENAME_WAIT),
            Err(_) => break,
        }
    }
    log_failure("renommage du fichier de travail impossible");
    Err(SubtitledError::CannotWrite)
}

/// Seule la raison technique va au journal ; le créateur reçoit `SubtitledError::message`.
fn log_failure(reason: &str) {
    eprintln!("version sous-titrée : {reason}");
}
