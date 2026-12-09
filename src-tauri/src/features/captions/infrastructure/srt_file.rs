// Le `.srt` d'une vidéo, lu et écrit pour l'éditeur des sous-titres (US-033). Lecture tolérante (celle de
// `srt_reader.rs`, US-013) ; écriture sûre : le texte va d'abord dans un fichier voisin, renommé
// ensuite sur le `.srt`. Un `.srt` verrouillé par un autre logiciel, ou un disque plein, fait échouer
// l'écriture sans toucher au `.srt` : le créateur ne perd jamais l'ancien fichier.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::features::captions::domain::caption_cues::srt_path_of;
use crate::features::captions::domain::caption_edit::EditedCaptions;
use crate::features::captions::domain::srt_reader::SrtReader;

/// Taille maximale d'un `.srt` lu (2 Mo : des heures de sous-titres). Au-delà, le fichier est refusé.
pub const MAX_SRT_BYTES: u64 = 2 * 1024 * 1024;

/// Le contenu d'un `.srt`, au plus `MAX_SRT_BYTES` : au-delà, erreur `InvalidData`. Le fichier n'est
/// jamais chargé en entier au-delà de cette limite.
pub fn read_srt_bytes(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_SRT_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SRT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "fichier .srt trop gros",
        ));
    }
    Ok(bytes)
}

/// Ce qui empêche de lire ou d'écrire le `.srt`. Le détail va au journal, jamais au créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SrtFileError {
    /// Absent ou illisible (le fichier ne s'ouvre pas) : rien à lire.
    Unreadable,
    /// Le fichier n'a pas pu être remplacé (ouvert ailleurs, disque plein, accès refusé).
    CannotWrite,
}

pub struct SrtFile {
    path: PathBuf,
}

impl SrtFile {
    /// Le `.srt` à côté de cette vidéo (même nom, extension `.srt`).
    pub fn of_video(video: &Path) -> Self {
        Self {
            path: srt_path_of(video),
        }
    }

    /// Les phrases du fichier, dans l'ordre du temps. Un fichier vide donne zéro phrase : c'est à
    /// l'appelant de dire si cela suffit (une origine peut permettre d'y revenir).
    pub fn read(&self) -> Result<EditedCaptions, SrtFileError> {
        let bytes = read_srt_bytes(&self.path).map_err(|error| {
            log_failure("lecture", &error);
            SrtFileError::Unreadable
        })?;
        let cues = SrtReader::read_bytes(&bytes);
        Ok(EditedCaptions::from_cues(&cues))
    }

    /// Remplace le `.srt` par ces phrases (vidées retirées). Échec : l'ancien fichier reste tel quel.
    pub fn write(&self, captions: &EditedCaptions) -> Result<(), SrtFileError> {
        let temp = self.path.with_extension("srt.tmp");
        let written =
            fs::write(&temp, captions.to_srt()).and_then(|()| fs::rename(&temp, &self.path));
        if let Err(error) = written {
            // Le fichier voisin n'a plus de raison d'être ; s'il reste, le prochain essai le réécrit.
            let _ = fs::remove_file(&temp);
            log_failure("écriture", &error);
            return Err(SrtFileError::CannotWrite);
        }
        Ok(())
    }
}

/// Seule la nature de l'échec va au journal : le chemin contient le nom de la personne.
fn log_failure(action: &str, error: &io::Error) {
    eprintln!(
        "éditeur des sous-titres : {action} du .srt impossible ({:?})",
        error.kind()
    );
}
