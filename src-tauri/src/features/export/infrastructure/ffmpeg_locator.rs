// Cherche le `ffmpeg` utilisable du PC, à chaque export : d'abord le PATH, puis celui que Wouzz garde
// dans `%LOCALAPPDATA%\Wouzz\ffmpeg\`. Seules les entrées absolues du PATH comptent et le dossier
// courant est ignoré : un `ffmpeg.exe` posé à côté d'une vidéo n'est jamais lancé.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::ffmpeg_process::{FfmpegProcess, drain_lines};
use crate::features::captions::local_data_folder;

const PROGRAM_NAME: &str = "ffmpeg.exe";
const LOCAL_FOLDER_NAME: &str = "ffmpeg";
/// Les encodeurs sans lesquels un profil ne s'exporte pas.
const REQUIRED_ENCODERS: [&str; 2] = ["libx264", "aac"];
const CHECK_LIMIT: Duration = Duration::from_secs(10);
const CHECK_TICK: Duration = Duration::from_millis(20);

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
        Self::new(&path_variable, local_data_folder().join(LOCAL_FOLDER_NAME))
    }

    /// Le premier `ffmpeg` qui sait encoder tous les profils ; `None` s'il n'y en a pas.
    pub fn find(&self) -> Option<PathBuf> {
        self.candidates().into_iter().find(|path| is_usable(path))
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

/// `-encoders` doit citer exactement chaque encodeur requis, en moins de 10 s.
fn is_usable(program: &Path) -> bool {
    encoder_list(program).is_some_and(|lines| has_required_encoders(&lines))
}

fn encoder_list(program: &Path) -> Option<Vec<String>> {
    let arguments = ["-hide_banner", "-encoders"].map(OsString::from);
    let mut process = FfmpegProcess::spawn(program, &arguments).ok()?;
    let lines = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&lines);
    let (output, errors) = process.take_output();
    let readers = [
        drain_lines(output, move |line| {
            sink.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(line.to_string());
        }),
        drain_lines(errors, |_| {}),
    ];
    let started = Instant::now();
    let status = loop {
        match process.try_finished() {
            Ok(None) if started.elapsed() < CHECK_LIMIT => thread::sleep(CHECK_TICK),
            status => break status.ok().flatten(),
        }
    };
    // Trop lent : la fermeture du Job Object l'arrête, ce qui ferme aussi ses sorties.
    drop(process);
    for reader in readers {
        let _ = reader.join();
    }
    status.filter(|status| status.success())?;
    Some(std::mem::take(
        &mut *lines.lock().unwrap_or_else(PoisonError::into_inner),
    ))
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
