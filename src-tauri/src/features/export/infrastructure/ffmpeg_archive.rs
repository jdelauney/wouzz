// L'archive de l'outil d'export : d'où elle vient, ce qu'elle doit être, ce qu'on en sort. Tout est
// figé ici ; rien ne vient de la page ni d'un réglage.

use crate::features::captions::infrastructure::model_download::ModelSpec;
use crate::features::captions::infrastructure::winhttp_source::WinHttpSource;

/// Le code source de la version distribuée, cité par le `README.txt` de l'archive.
pub const SOURCES_URL: &str = "https://github.com/FFmpeg/FFmpeg/commit/74e4393595";

/// L'archive « essentials » 9.1 de gyan.dev : version, taille et empreinte figées.
const ARCHIVE_HOST: &str = "github.com";
const ARCHIVE_PATH: &str =
    "/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip";
const ARCHIVE_NAME: &str = "ffmpeg-9.1-essentials_build.zip";
const ARCHIVE_SIZE: u64 = 119_467_219;
const ARCHIVE_SHA256: &str = "b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd";
const PROGRAM_ENTRY: &str = "ffmpeg-9.1-essentials_build/bin/ffmpeg.exe";
const LICENSE_ENTRY: &str = "ffmpeg-9.1-essentials_build/LICENSE";
const HTTPS_PORT: u16 = 443;

/// L'archive attendue et, dans elle, les deux seuls fichiers qu'on en sort.
#[derive(Debug, Clone)]
pub struct ArchiveSpec {
    pub file: ModelSpec,
    pub program_entry: String,
    pub license_entry: String,
}

impl ArchiveSpec {
    pub fn official() -> Self {
        Self {
            file: ModelSpec {
                file_name: ARCHIVE_NAME.to_string(),
                size: ARCHIVE_SIZE,
                sha256: ARCHIVE_SHA256.to_string(),
            },
            program_entry: PROGRAM_ENTRY.to_string(),
            license_entry: LICENSE_ENTRY.to_string(),
        }
    }
}

/// La lecture de l'archive officielle, en HTTPS ; la redirection de GitHub est suivie par WinHTTP, qui
/// refuse de passer de HTTPS à HTTP.
pub(super) fn official_source() -> WinHttpSource {
    WinHttpSource::new(ARCHIVE_HOST, ARCHIVE_PATH, HTTPS_PORT, true)
}
