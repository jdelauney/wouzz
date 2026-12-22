// Cherche le `ffmpeg` utilisable du PC, à chaque export : d'abord le PATH, puis celui que Wouzz garde
// dans `%LOCALAPPDATA%\Wouzz\ffmpeg\`. Seules les entrées absolues du PATH comptent et le dossier
// courant est ignoré : un `ffmpeg.exe` posé à côté d'une vidéo n'est jamais lancé.
// En développement, `WOUZZ_DEV_IGNORE_FFMPEG=1` fait ignorer le PATH (pour essayer le téléchargement).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::ffmpeg_process::run_reading;
use crate::features::captions::local_data_folder;

pub(super) const PROGRAM_NAME: &str = "ffmpeg.exe";
pub(super) const LOCAL_FOLDER_NAME: &str = "ffmpeg";
/// Les encodeurs sans lesquels un profil ne s'exporte pas.
const REQUIRED_ENCODERS: [&str; 2] = ["libx264", "aac"];
/// La réduction des profils s'en sert ; elle manque avant FFmpeg 4.3.
const REQUIRED_SCALE_OPTION: &str = "force_divisible_by";
const CHECK_LIMIT: Duration = Duration::from_secs(10);

pub struct FfmpegLocator {
    path_variable: OsString,
    local_folder: PathBuf,
}

impl FfmpegLocator {
    pub fn new(path_variable: &OsStr, local_folder: PathBuf) -> Self {
        Self {
            path_variable: path_variable.to_os_string(),
            local_folder,
        }
    }

    pub fn for_app() -> Self {
        let path_variable = std::env::var_os("PATH").unwrap_or_default();
        let path_variable = searched_path(path_variable, dev_ignore_value());
        Self::new(&path_variable, local_data_folder().join(LOCAL_FOLDER_NAME))
    }

    /// Le premier `ffmpeg` qui sait encoder tous les profils ; `None` s'il n'y en a pas.
    /// `cancel` levé : la recherche s'arrête et ne rend rien.
    pub fn find(&self, cancel: &AtomicBool) -> Option<PathBuf> {
        self.candidates()
            .into_iter()
            .take_while(|_| !cancel.load(Ordering::Relaxed))
            .find(|path| is_usable(path, CHECK_LIMIT, cancel))
    }

    /// Les `ffmpeg.exe` présents, dans l'ordre de préférence.
    fn candidates(&self) -> Vec<PathBuf> {
        std::env::split_paths(&self.path_variable)
            .chain(std::iter::once(self.local_folder.clone()))
            .filter(|folder| folder.is_absolute())
            .map(|folder| folder.join(PROGRAM_NAME))
            .filter(|program| program.is_file())
            .collect()
    }
}

#[cfg(debug_assertions)]
fn dev_ignore_value() -> Option<OsString> {
    std::env::var_os("WOUZZ_DEV_IGNORE_FFMPEG")
}

/// La version installée ne lit pas la variable de développement.
#[cfg(not(debug_assertions))]
fn dev_ignore_value() -> Option<OsString> {
    None
}

/// Le PATH à parcourir : aucun quand le développement demande de l'ignorer. L'outil que Wouzz a
/// téléchargé reste cherché.
fn searched_path(path_variable: OsString, dev_ignore: Option<OsString>) -> OsString {
    if dev_ignore.is_some_and(|value| value == "1") {
        OsString::new()
    } else {
        path_variable
    }
}

/// L'outil doit citer chaque encodeur requis et l'option de taille requise, le tout dans le délai (10 s
/// à chaque export). Un abandon (`cancel`) arrête le contrôle aussitôt ; l'outil n'est alors pas retenu.
pub(super) fn is_usable(program: &Path, limit: Duration, cancel: &AtomicBool) -> bool {
    let deadline = Instant::now() + limit;
    let keeps_waiting = || !cancel.load(Ordering::Relaxed) && Instant::now() < deadline;
    let cites = |arguments: &[&str], is_enough: fn(&[String]) -> bool| {
        lines_of(program, arguments, keeps_waiting).is_some_and(|lines| is_enough(&lines))
    };
    cites(&["-hide_banner", "-encoders"], has_required_encoders)
        && cites(&["-hide_banner", "-h", "filter=scale"], has_required_option)
}

/// Les lignes écrites par `ffmpeg` avec ces arguments ; `None` s'il n'a pas réussi à temps.
fn lines_of(
    program: &Path,
    arguments: &[&str],
    keeps_waiting: impl FnMut() -> bool,
) -> Option<Vec<String>> {
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    let lines = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&lines);
    let keep = move |line: &str| {
        sink.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line.to_string());
    };
    run_reading(program, &arguments, keep, keeps_waiting).filter(|status| status.success())?;
    Some(std::mem::take(
        &mut *lines.lock().unwrap_or_else(PoisonError::into_inner),
    ))
}

/// L'aide du filtre `scale` nomme chaque option en début de ligne.
fn has_required_option(lines: &[String]) -> bool {
    lines
        .iter()
        .any(|line| line.split_whitespace().next() == Some(REQUIRED_SCALE_OPTION))
}

/// Chaque ligne d'un encodeur est « drapeaux nom description » : le nom est le deuxième champ.
fn has_required_encoders(lines: &[String]) -> bool {
    REQUIRED_ENCODERS.iter().all(|required| {
        lines
            .iter()
            .any(|line| line.split_whitespace().nth(1) == Some(*required))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoders_must_be_cited_exactly() {
        let lines = |names: &[&str]| -> Vec<String> {
            names
                .iter()
                .map(|name| format!(" V....D {name}   description libx264 aac"))
                .collect()
        };
        assert!(has_required_encoders(&lines(&["libx264", "aac"])));
        assert!(!has_required_encoders(&lines(&["libx264rgb", "aac"])));
        assert!(!has_required_encoders(&lines(&["libx264", "aac_mf"])));
    }

    #[test]
    fn the_scale_option_must_be_listed_by_name() {
        let help = |line: &str| vec![line.to_string()];
        assert!(has_required_option(&help(
            "   force_divisible_by <int>  ..FV....... round"
        )));
        assert!(!has_required_option(&help(
            "   force_original_aspect_ratio <int>  see force_divisible_by"
        )));
        assert!(!has_required_option(&help("Unknown filter 'scale'.")));
    }

    #[test]
    fn the_development_variable_ignores_the_path_only_when_set_to_one() {
        let path = || OsString::from("C:\\outils");
        assert_eq!(searched_path(path(), Some("1".into())), OsString::new());
        assert_eq!(searched_path(path(), Some("0".into())), path());
        assert_eq!(searched_path(path(), None), path());
    }

    #[test]
    fn relative_path_entries_are_ignored() {
        // Le dossier courant des tests est celui du paquet : un PATH relatif ne doit rien y trouver.
        let folder = std::env::temp_dir().join(format!("wouzz-locator-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("dossier de test");
        std::fs::write(folder.join(PROGRAM_NAME), b"").expect("faux programme");
        let relative = FfmpegLocator::new(OsStr::new(".;;src"), PathBuf::from("relatif"));
        let absolute = FfmpegLocator::new(folder.as_os_str(), PathBuf::from("relatif"));

        assert!(relative.candidates().is_empty());
        assert_eq!(absolute.candidates(), vec![folder.join(PROGRAM_NAME)]);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
