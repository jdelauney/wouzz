// Pourquoi un enregistrement n'a pas démarré, en quelques causes que le créateur comprend. Le détail
// technique (code Windows, chemin) va au journal, jamais à l'écran.

/// La cause d'un démarrage manqué, hors disque plein (qui a sa propre notification).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFailure {
    /// Le dossier des vidéos est inaccessible ou la vidéo n'a pas pu y être créée.
    Folder,
    /// Aucun écran à enregistrer n'a été trouvé.
    Screen,
    /// La capture ou l'encodeur vidéo n'a pas pu démarrer.
    Capture,
}

impl StartFailure {
    /// La cause en mots simples, avec ce que le créateur peut faire.
    pub fn explanation(self) -> &'static str {
        match self {
            Self::Folder => {
                "Wouzz n'a pas pu créer la vidéo dans le dossier Vidéos\\Wouzz. Vérifiez que ce dossier est accessible, puis réessayez."
            }
            Self::Screen => {
                "Wouzz n'a pas trouvé l'écran à enregistrer. Vérifiez que l'écran est branché, puis réessayez."
            }
            Self::Capture => {
                "La capture de l'écran n'a pas pu démarrer. Fermez les programmes qui utilisent l'écran ou la vidéo, puis réessayez."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cause_is_explained_without_a_raw_code_or_a_full_path() {
        for cause in [
            StartFailure::Folder,
            StartFailure::Screen,
            StartFailure::Capture,
        ] {
            let text = cause.explanation();
            assert!(!text.contains(":\\"), "{cause:?}");
            assert!(!text.contains("0x"), "{cause:?}");
            assert!(!text.to_lowercase().contains("error"), "{cause:?}");
        }
    }
}
