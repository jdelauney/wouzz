// Le choix du dossier des vidéos : le port `FolderPicker` (la boîte « Choisir un dossier » de Windows,
// doublée dans les tests) et la règle d'acceptation. Le chemin vient TOUJOURS de la boîte ouverte par le
// cœur, jamais de la page (S5) ; il n'est gardé que s'il tient en 260 caractères et que Wouzz peut y
// écrire. Les messages ne montrent jamais un chemin technique ni un code d'erreur (S11).

use std::path::{Path, PathBuf};

use super::camera_appearance::is_valid_folder_text;

pub const NOT_WRITABLE_MESSAGE: &str = "Wouzz ne peut pas écrire dans ce dossier. Choisissez-en un autre : l'ancien dossier est gardé.";
pub const TOO_LONG_MESSAGE: &str =
    "Le chemin de ce dossier est trop long. Choisissez-en un autre : l'ancien dossier est gardé.";
pub const DIALOG_FAILED_MESSAGE: &str =
    "La boîte « Choisir un dossier » n'a pas pu s'ouvrir. L'ancien dossier est gardé.";
pub const ALREADY_OPEN_MESSAGE: &str = "La boîte « Choisir un dossier » est déjà ouverte.";

/// La boîte n'a pas pu s'ouvrir ou s'est fermée sur une erreur (la raison technique va au journal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickFailed;

/// La boîte « Choisir un dossier » de Windows. `owner` est la poignée de la fenêtre Réglages (la boîte
/// s'ouvre au-dessus d'elle), `None` sans propriétaire. Bloquante : à n'appeler que sur un fil à part.
pub trait FolderPicker: Send + Sync {
    /// `Ok(None)` : la personne a annulé.
    fn pick(&self, owner: Option<isize>) -> Result<Option<PathBuf>, PickFailed>;
}

/// Pourquoi le dossier choisi est refusé ; l'ancien dossier reste en place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderRefused {
    TooLong,
    NotWritable,
    DialogFailed,
}

impl FolderRefused {
    pub fn message(self) -> &'static str {
        match self {
            Self::TooLong => TOO_LONG_MESSAGE,
            Self::NotWritable => NOT_WRITABLE_MESSAGE,
            Self::DialogFailed => DIALOG_FAILED_MESSAGE,
        }
    }
}

/// Ouvre la boîte, puis n'accepte le dossier que s'il est assez court et inscriptible
/// (`can_write` : l'essai d'un fichier temporaire, effacé aussitôt). `Ok(None)` : annulé.
pub fn choose_folder(
    picker: &dyn FolderPicker,
    owner: Option<isize>,
    can_write: impl Fn(&Path) -> bool,
) -> Result<Option<PathBuf>, FolderRefused> {
    let picked = picker
        .pick(owner)
        .map_err(|_| FolderRefused::DialogFailed)?;
    let Some(folder) = picked else {
        return Ok(None);
    };
    if !is_valid_folder_text(&folder.to_string_lossy()) {
        return Err(FolderRefused::TooLong);
    }
    if !can_write(&folder) {
        return Err(FolderRefused::NotWritable);
    }
    Ok(Some(folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Picked(Result<Option<PathBuf>, PickFailed>);

    impl FolderPicker for Picked {
        fn pick(&self, _owner: Option<isize>) -> Result<Option<PathBuf>, PickFailed> {
            self.0.clone()
        }
    }

    fn picker(path: &str) -> Picked {
        Picked(Ok(Some(PathBuf::from(path))))
    }

    #[test]
    fn a_writable_folder_is_accepted() {
        let chosen = choose_folder(&picker("D:\\Tutoriels"), None, |_| true);
        assert_eq!(chosen, Ok(Some(PathBuf::from("D:\\Tutoriels"))));
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_refused_with_a_message() {
        let chosen = choose_folder(&picker("D:\\Lecture seule"), None, |_| false);
        assert_eq!(chosen, Err(FolderRefused::NotWritable));
        let message = FolderRefused::NotWritable.message();
        assert!(message.contains("l'ancien dossier est gardé"));
        assert!(!message.contains(":\\"));
    }

    #[test]
    fn a_path_over_260_characters_is_refused_before_any_write_test() {
        let long = format!("D:\\{}", "a".repeat(300));
        let chosen = choose_folder(&picker(&long), None, |_| panic!("pas d'essai d'écriture"));
        assert_eq!(chosen, Err(FolderRefused::TooLong));
    }

    #[test]
    fn cancelling_changes_nothing() {
        let cancelled = Picked(Ok(None));
        assert_eq!(choose_folder(&cancelled, None, |_| true), Ok(None));
    }

    #[test]
    fn a_dialog_that_fails_is_a_refusal_not_a_crash() {
        let broken = Picked(Err(PickFailed));
        assert_eq!(
            choose_folder(&broken, None, |_| true),
            Err(FolderRefused::DialogFailed)
        );
    }
}
