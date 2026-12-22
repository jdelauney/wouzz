// Ce qui empêche d'exporter et ce qu'on en dit au créateur. Aucun chemin ni sortie de `ffmpeg`.

/// Ce qui empêche d'exporter. Le détail technique va au journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportError {
    VideoNotFound,
    /// La version sous-titrée choisie n'est plus là.
    SubtitledNotFound,
    /// `ffmpeg` n'a pas pu encoder la vidéo.
    Failed,
    /// Le dossier refuse l'écriture, ou le fichier fini n'a pas pu prendre son nom.
    CannotWrite,
    /// La place a manqué pendant l'export.
    DiskFull,
    /// La limite de poids ne laisse pas assez de débit pour cette durée : rien n'est encodé.
    LimitTooLow,
    /// Encore trop lourd après le dernier essai.
    OverLimit,
    /// Sans durée, aucune limite de poids ne peut être garantie.
    UnknownDuration,
    Cancelled,
}

impl ExportError {
    /// Le message du créateur : sans chemin ni sortie de `ffmpeg`, avec une piste.
    pub fn message(self) -> &'static str {
        match self {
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
                "La vidéo exportée n'a pas pu être écrite. La vidéo d'origine est intacte. Vérifiez que le dossier de la vidéo accepte l'écriture (droits, antivirus), puis réessayez."
            }
            Self::DiskFull => {
                "Le disque est plein : l'export s'est arrêté. Libérez de la place, puis relancez l'export. La vidéo d'origine est intacte."
            }
            Self::LimitTooLow => {
                "La limite est trop basse pour cette vidéo : aucun fichier n'a été créé. Choisissez une limite plus haute."
            }
            Self::OverLimit => {
                "La vidéo dépassait encore la limite après trois essais : aucun fichier n'a été créé. Choisissez une limite plus haute."
            }
            Self::UnknownDuration => {
                "La durée de cette vidéo est illisible : Wouzz ne peut pas garantir la limite de poids. Aucun fichier n'a été créé. Choisissez un autre profil."
            }
            Self::Cancelled => "Export annulé. La vidéo est intacte.",
        }
    }
}

/// Le code de sortie de `ffmpeg` est celui de l'erreur système, en négatif : -28 = « plus de place »
/// (`ENOSPC`), -13 = « accès refusé » (`EACCES`).
const EXIT_NO_SPACE: i32 = -28;
const EXIT_ACCESS_DENIED: i32 = -13;
/// Sous cet espace libre, un export en échec a manqué de place : une écriture de `ffmpeg` en demande
/// au plus quelques mégaoctets.
const FULL_DISK_BYTES: u64 = 16 * 1024 * 1024;

/// Ce qu'on constate après un échec de `ffmpeg`, avant d'effacer son fichier de travail.
#[derive(Clone, Copy, Debug)]
pub struct FailureSigns {
    pub exit_code: Option<i32>,
    /// L'espace libre du disque de la vidéo ; `None` s'il n'a pas pu être lu.
    pub free_bytes: Option<u64>,
    pub has_source: bool,
    /// Wouzz peut créer un fichier dans le dossier de la vidéo.
    pub can_write: bool,
}

impl FailureSigns {
    /// La situation reconnue sur un signe sûr ; sinon `Failed`, sans rien deviner.
    pub fn diagnosis(self) -> ExportError {
        if !self.has_source {
            return ExportError::VideoNotFound;
        }
        let is_full = self.exit_code == Some(EXIT_NO_SPACE)
            || self.free_bytes.is_some_and(|free| free < FULL_DISK_BYTES);
        if is_full {
            return ExportError::DiskFull;
        }
        if !self.can_write || self.exit_code == Some(EXIT_ACCESS_DENIED) {
            return ExportError::CannotWrite;
        }
        ExportError::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDINARY: FailureSigns = FailureSigns {
        exit_code: Some(1),
        free_bytes: Some(50 * 1024 * 1024 * 1024),
        has_source: true,
        can_write: true,
    };

    #[test]
    fn a_full_disk_is_recognized_by_its_exit_code_or_its_free_space() {
        for signs in [
            FailureSigns {
                exit_code: Some(-28),
                ..ORDINARY
            },
            FailureSigns {
                free_bytes: Some(FULL_DISK_BYTES - 1),
                ..ORDINARY
            },
        ] {
            assert_eq!(signs.diagnosis(), ExportError::DiskFull, "{signs:?}");
        }
    }

    #[test]
    fn without_a_sure_sign_the_failure_stays_general() {
        for signs in [
            ORDINARY,
            FailureSigns {
                free_bytes: None,
                exit_code: None,
                ..ORDINARY
            },
            FailureSigns {
                free_bytes: Some(FULL_DISK_BYTES),
                ..ORDINARY
            },
        ] {
            assert_eq!(signs.diagnosis(), ExportError::Failed, "{signs:?}");
        }
    }

    #[test]
    fn a_missing_video_and_a_refused_writing_have_their_own_message() {
        let missing = FailureSigns {
            has_source: false,
            free_bytes: Some(0),
            ..ORDINARY
        };
        assert_eq!(missing.diagnosis(), ExportError::VideoNotFound);
        for signs in [
            FailureSigns {
                can_write: false,
                ..ORDINARY
            },
            FailureSigns {
                exit_code: Some(-13),
                ..ORDINARY
            },
        ] {
            assert_eq!(signs.diagnosis(), ExportError::CannotWrite, "{signs:?}");
        }
    }
}
