// Ce qui empêche d'exporter et ce qu'on en dit au créateur. Aucun chemin ni sortie de `ffmpeg`.

/// Ce qui empêche d'exporter. Le détail technique va au journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportError {
    /// Aucun `ffmpeg` utilisable sur le PC.
    NoTool,
    VideoNotFound,
    /// La version sous-titrée choisie n'est plus là.
    SubtitledNotFound,
    /// `ffmpeg` n'a pas pu encoder la vidéo.
    Failed,
    /// Le fichier fini n'a pas pu prendre son nom.
    CannotWrite,
    Cancelled,
}

impl ExportError {
    /// Le message du créateur : sans chemin ni sortie de `ffmpeg`, avec une piste.
    pub fn message(self) -> &'static str {
        match self {
            Self::NoTool => {
                "Wouzz n'a pas trouvé FFmpeg (avec libx264) sur ce PC. Installez-le, puis réessayez. La vidéo est intacte."
            }
            Self::VideoNotFound => {
                "La vidéo est introuvable. Vérifiez qu'elle est toujours dans son dossier."
            }
            Self::SubtitledNotFound => {
                "La version sous-titrée est introuvable. Rien n'a été exporté ; la vidéo d'origine est intacte."
            }
            Self::Failed => {
                "L'export n'a pas abouti. La vidéo est intacte. Vérifiez la place sur le disque, puis réessayez."
            }
            Self::CannotWrite => {
                "La vidéo exportée n'a pas pu être écrite. La vidéo d'origine est intacte."
            }
            Self::Cancelled => "Export annulé. La vidéo est intacte.",
        }
    }
}
