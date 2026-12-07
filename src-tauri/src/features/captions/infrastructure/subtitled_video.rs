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
use std::thread;
use std::time::Duration;

use windows_capture::encoder::VideoEncoder;

use super::caption_painter::CaptionPainter;
use super::file_flags::set_hidden;
use super::memory_budget::MemoryBudget;
use super::video_reader::{Decoded, VideoReader};
use crate::features::captions::domain::caption_cues::{Cue, srt_path_of};
use crate::features::captions::domain::srt_reader::{SrtReader, cue_index_at};
use crate::features::captions::domain::subtitled_name::SubtitledName;
use crate::features::recording::domain::av_clock::TICKS_PER_SECOND;
use crate::features::recording::finish::MoveRefused;
use crate::features::recording::infrastructure::video_encoding::create_encoder;
use crate::features::recording::infrastructure::video_move::move_without_replacing;

const TICKS_PER_MILLISECOND: i64 = TICKS_PER_SECOND / 1_000;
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
                "La version sous-titrée n'a pas pu être écrite (disque plein ?). La vidéo est intacte."
            }
        }
    }
}

/// Crée `<nom> (sous-titres).mp4` à côté de `video`, avec le `.srt` qui est sur le disque. Rend le
/// fichier créé.
pub fn create_subtitled_video(video: &Path) -> Result<PathBuf, SubtitledError> {
    let cues = read_cues(video)?;
    let (target, part) = target_and_part(video)?;
    let burned = burn_into(video, &part, &cues);
    let published = burned.and_then(|()| publish(&part, &target));
    if published.is_err() {
        let _ = fs::remove_file(&part);
    }
    published.map(|()| target)
}

fn read_cues(video: &Path) -> Result<Vec<Cue>, SubtitledError> {
    let bytes = fs::read(srt_path_of(video)).map_err(|_| SubtitledError::NoCaptions)?;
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

fn burn_into(video: &Path, part: &Path, cues: &[Cue]) -> Result<(), SubtitledError> {
    let mut reader = VideoReader::open(video).map_err(|error| {
        log_failure(&format!("lecture : {}", error.0));
        SubtitledError::CannotRead
    })?;
    let encoder = create_encoder(part, reader.size, reader.has_sound()).map_err(|error| {
        log_failure(&format!("encodeur : {error}"));
        SubtitledError::CannotEncode
    })?;
    set_hidden(part, true);
    let mut burner = Burner {
        encoder,
        painter: CaptionPainter::new(reader.size),
        cues,
        budget: MemoryBudget::start(),
    };
    while let Some(decoded) = reader.read_next().map_err(|error| {
        log_failure(&format!("lecture : {}", error.0));
        SubtitledError::CannotRead
    })? {
        burner.handle(decoded)?;
    }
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
    budget: MemoryBudget,
}

impl Burner<'_> {
    fn handle(&mut self, decoded: Decoded) -> Result<(), SubtitledError> {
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

    /// Écrit la réplique de cet instant, s'il y en a une.
    fn burn(&mut self, pixels: &mut [u8], timestamp: i64) {
        let milliseconds = timestamp / TICKS_PER_MILLISECOND;
        if let Some(index) = cue_index_at(self.cues, milliseconds) {
            self.painter.paint(pixels, index, &self.cues[index].lines);
        }
    }
}

/// Le fichier de travail devient la version sous-titrée, sans écraser personne.
fn publish(part: &Path, target: &Path) -> Result<(), SubtitledError> {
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
