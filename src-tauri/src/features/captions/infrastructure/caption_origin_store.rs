// La transcription de départ des sous-titres (US-033) : copiée une seule fois, au premier
// enregistrement du créateur (avant que le `.srt` soit écrasé), dans `%LOCALAPPDATA%\Wouzz\captions-origin\`.
// Le dossier des vidéos du créateur ne reçoit ainsi que ses vidéos et leurs `.srt`. Le fichier porte
// une empreinte du chemin de la vidéo ; il suit la vidéo quand elle est renommée (US-006). Une origine
// ne vaut que pour les phrases qui gardent leurs heures : celle d'une autre vidéo, qui reprend le nom
// d'une vidéo supprimée, est ignorée.
// Le chemin de la vidéo de chaque origine est gardé à part, dans le dossier voisin `captions-origin-videos\`
// (`<empreinte>.video`) : sans lui, l'empreinte ne dit pas quelle vidéo effacer. Au lancement, les origines
// dont la vidéo n'existe plus sont effacées (`clean_orphans`).

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::features::captions::domain::caption_edit::EditedCaptions;
use crate::features::captions::domain::srt_reader::SrtReader;
use crate::features::captions::editing_session::{CaptionOriginStore, OriginLoad};
use crate::features::captions::infrastructure::srt_file::read_srt_bytes;
use crate::features::captions::local_data_folder;

const FOLDER_NAME: &str = "captions-origin";
const POINTER_EXTENSION: &str = "video";
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// L'adaptateur fichier du port `CaptionOriginStore`.
#[derive(Clone, Debug)]
pub struct FileCaptionOriginStore {
    folder: PathBuf,
    /// Le dossier voisin qui garde le chemin de chaque vidéo (un fichier `.video` par origine).
    videos: PathBuf,
}

impl FileCaptionOriginStore {
    /// Les transcriptions de départ rangées dans ce dossier (créé au premier enregistrement).
    pub fn new(folder: PathBuf) -> Self {
        let videos = videos_folder_of(&folder);
        Self { folder, videos }
    }

    /// Le dossier de Wouzz : `%LOCALAPPDATA%\Wouzz\captions-origin`.
    pub fn for_app() -> Self {
        Self::new(local_data_folder().join(FOLDER_NAME))
    }

    fn file_of(&self, video: &Path) -> PathBuf {
        self.origin_named(&fingerprint(video))
    }

    fn pointer_of(&self, video: &Path) -> PathBuf {
        self.pointer_named(&fingerprint(video))
    }

    fn origin_named(&self, stem: &str) -> PathBuf {
        self.folder.join(format!("{stem}.srt"))
    }

    fn pointer_named(&self, stem: &str) -> PathBuf {
        self.videos.join(format!("{stem}.{POINTER_EXTENSION}"))
    }

    /// L'origine gardée telle qu'elle se lit, sans vérifier qu'elle vaut pour cette vidéo.
    fn read_origin(&self, video: &Path) -> OriginLoad {
        let bytes = match read_srt_bytes(&self.file_of(video)) {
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

    /// Au lancement, sur un fil à part : efface chaque origine dont la vidéo n'existe plus (ou dont le
    /// fichier de chemin manque), avec son chemin ; puis les chemins restés sans origine. Le journal
    /// ne garde que la nature de l'erreur.
    pub fn clean_orphans(&self) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        for entry in entries.flatten() {
            let Some(stem) = stem_of(&entry.path(), "srt") else {
                continue;
            };
            if !self.keeps_video(&stem) {
                let removed = remove_if_present(&entry.path())
                    .and_then(|()| remove_if_present(&self.pointer_named(&stem)));
                if let Err(error) = removed {
                    eprintln!("sous-titres : origine non effacée ({:?})", error.kind());
                }
            }
        }
        self.clean_stray_pointers();
    }

    /// Vrai si le fichier de chemin de cette origine existe et désigne une vidéo qui existe encore.
    fn keeps_video(&self, stem: &str) -> bool {
        fs::read_to_string(self.pointer_named(stem)).is_ok_and(|text| Path::new(&text).is_file())
    }

    /// Les fichiers de chemin dont l'origine n'existe plus (écriture interrompue) sont effacés.
    fn clean_stray_pointers(&self) {
        let Ok(entries) = fs::read_dir(&self.videos) else {
            return;
        };
        for entry in entries.flatten() {
            let Some(stem) = stem_of(&entry.path(), POINTER_EXTENSION) else {
                continue;
            };
            if self.origin_named(&stem).is_file() {
                continue;
            }
            if remove_if_present(&entry.path()).is_err() {
                eprintln!("sous-titres : chemin de vidéo restant non effacé");
            }
        }
    }
}

/// Vrai si chaque phrase de `opened` (le `.srt` lu à l'ouverture) a une phrase de `origin` à la même
/// heure de début. Les heures ne changent jamais et une phrase vidée est seulement retirée, donc une
/// origine de la vidéo passe toujours ce contrôle. Un `.srt` vide passe aussi (rien à vérifier).
fn covers(origin: &EditedCaptions, opened: &EditedCaptions) -> bool {
    let starts: HashSet<i64> = origin.cues().iter().map(|cue| cue.start_ms()).collect();
    opened
        .cues()
        .iter()
        .all(|cue| starts.contains(&cue.start_ms()))
}

impl CaptionOriginStore for FileCaptionOriginStore {
    fn keep_once(&self, video: &Path, captions: &EditedCaptions) -> io::Result<()> {
        // Seule une origine absente, ou lisible mais étrangère, est écrite. Une origine valable reste, et une
        // origine illisible (verrou passager, fichier abîmé) reste intacte : elle ne doit pas perdre la vraie transcription.
        if !matches!(self.load(video, captions), OriginLoad::Absent) {
            return Ok(());
        }
        fs::create_dir_all(&self.folder)?;
        fs::create_dir_all(&self.videos)?;
        // Le chemin de la vidéo d'abord : une origine sans chemin serait effacée au prochain lancement.
        let pointer = self.pointer_of(video);
        write_atomic(&pointer, pointer_text(video)?.as_bytes())?;
        let written = write_atomic(&self.file_of(video), captions.to_srt().as_bytes());
        if written.is_err() {
            let _ = fs::remove_file(&pointer);
        }
        written
    }

    fn load(&self, video: &Path, opened: &EditedCaptions) -> OriginLoad {
        match self.read_origin(video) {
            OriginLoad::Kept(origin) if covers(&origin, opened) => OriginLoad::Kept(origin),
            // Une origine qui ne vaut pas pour cette vidéo est traitée comme absente.
            OriginLoad::Kept(_) => OriginLoad::Absent,
            other => other,
        }
    }

    fn follow_rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let (source, target) = (self.file_of(from), self.file_of(to));
        if source == target {
            return Ok(());
        }
        // Le nouveau nom était libre : une origine restée là est orpheline, la vidéo n'en a pas à suivre.
        if !source.is_file() {
            remove_if_present(&target)?;
            return remove_if_present(&self.pointer_of(to));
        }
        // Le chemin du nouveau nom d'abord : une origine sans chemin serait effacée au prochain lancement.
        fs::create_dir_all(&self.videos)?;
        write_atomic(&self.pointer_of(to), pointer_text(to)?.as_bytes())?;
        // Remplace l'origine orpheline éventuelle : le renommage remplace un fichier existant.
        fs::rename(&source, &target)?;
        remove_if_present(&self.pointer_of(from))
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

/// Le dossier voisin des origines : `<nom du dossier des origines>-videos`, dans le même parent.
fn videos_folder_of(origins: &Path) -> PathBuf {
    let mut name = origins
        .file_name()
        .unwrap_or(OsStr::new("origines"))
        .to_os_string();
    name.push("-videos");
    origins.with_file_name(name)
}

/// Le chemin de la vidéo tel qu'il est gardé. Un chemin qui n'est pas de l'UTF-8 ne se garde pas.
fn pointer_text(video: &Path) -> io::Result<&str> {
    video
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "chemin non UTF-8"))
}

/// Écrit dans un fichier voisin puis le renomme : jamais de fichier à moitié écrit, que le prochain
/// essai prendrait pour le bon. Échec : le fichier voisin est effacé, l'ancien fichier reste.
fn write_atomic(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temp_name = target.as_os_str().to_os_string();
    temp_name.push(".tmp");
    let temp = PathBuf::from(temp_name);
    let written = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, target));
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

/// Efface un fichier s'il existe ; absent, c'est déjà fait.
fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Le nom sans extension d'un fichier `<nom>.<extension>` existant ; `None` pour tout autre chemin.
fn stem_of(path: &Path, extension: &str) -> Option<String> {
    if path.extension()? != extension || !path.is_file() {
        return None;
    }
    path.file_stem()?.to_str().map(str::to_string)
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
