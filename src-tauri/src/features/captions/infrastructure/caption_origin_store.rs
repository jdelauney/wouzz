// La transcription de départ des sous-titres (US-033) : copiée une seule fois, au premier
// enregistrement du créateur (avant que le `.srt` soit écrasé), dans `%LOCALAPPDATA%\Wouzz\captions-origin\`.
// Le dossier des vidéos du créateur ne reçoit ainsi que ses vidéos et leurs `.srt`. Le fichier porte
// une empreinte du chemin de la vidéo ; il suit la vidéo quand elle est renommée (US-006).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::features::captions::domain::caption_edit::EditedCaptions;
use crate::features::captions::domain::srt_reader::SrtReader;
use crate::features::captions::editing_session::{CaptionOriginStore, OriginLoad};
use crate::features::captions::local_data_folder;

const FOLDER_NAME: &str = "captions-origin";
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// L'adaptateur fichier du port `CaptionOriginStore`.
#[derive(Clone, Debug)]
pub struct FileCaptionOriginStore {
    folder: PathBuf,
}

impl FileCaptionOriginStore {
    /// Les transcriptions de départ rangées dans ce dossier (créé au premier enregistrement).
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Le dossier de Wouzz : `%LOCALAPPDATA%\Wouzz\captions-origin`.
    pub fn for_app() -> Self {
        Self::new(local_data_folder().join(FOLDER_NAME))
    }

    fn file_of(&self, video: &Path) -> PathBuf {
        self.folder.join(format!("{}.srt", fingerprint(video)))
    }
}

impl CaptionOriginStore for FileCaptionOriginStore {
    fn keep_once(&self, video: &Path, captions: &EditedCaptions) -> io::Result<()> {
        let target = self.file_of(video);
        if target.exists() {
            return Ok(());
        }
        fs::create_dir_all(&self.folder)?;
        // Écrit à côté puis renommé : jamais d'origine à moitié écrite, que le prochain essai prendrait pour la bonne.
        let temp = target.with_extension("srt.tmp");
        let written = fs::write(&temp, captions.to_srt()).and_then(|()| fs::rename(&temp, &target));
        if written.is_err() {
            let _ = fs::remove_file(&temp);
        }
        written
    }

    fn load(&self, video: &Path) -> OriginLoad {
        let bytes = match fs::read(self.file_of(video)) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return OriginLoad::Absent,
            Err(_) => return OriginLoad::Unreadable,
        };
        let cues = SrtReader::read_bytes(&bytes);
        if cues.is_empty() {
            return OriginLoad::Unreadable;
        }
        OriginLoad::Kept(EditedCaptions::from_cues(&cues))
    }

    fn follow_rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let (source, target) = (self.file_of(from), self.file_of(to));
        if source == target || !source.is_file() {
            return Ok(());
        }
        // Comme `move_srt` : une origine déjà là sous le nouveau nom n'est jamais écrasée.
        if target.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "une origine existe déjà sous ce nom",
            ));
        }
        fs::rename(source, target)
    }
}

/// La vidéo a changé de nom : son origine la suit. Un échec va au journal (nature seulement : le
/// chemin contient le nom de la personne) et ne fait jamais échouer le renommage.
pub fn follow_video_rename(store: &dyn CaptionOriginStore, from: &Path, to: &Path) {
    if let Err(error) = store.follow_rename(from, to) {
        eprintln!(
            "sous-titres : l'origine n'a pas suivi le renommage ({:?})",
            error.kind()
        );
    }
}

/// Empreinte FNV-1a (64 bits) du chemin, en minuscules (Windows ne distingue pas la casse) : stable
/// d'une version de Rust à l'autre, contrairement à `DefaultHasher`.
fn fingerprint(video: &Path) -> String {
    let lowered = video.to_string_lossy().to_lowercase();
    let hash = lowered.bytes().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    });
    format!("{hash:016x}")
}
