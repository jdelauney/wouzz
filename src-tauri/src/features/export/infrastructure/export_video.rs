// Exporte une vidéo : `ffmpeg` la lit et écrit un fichier de travail caché `.<nom>.export.part`, renommé à la
// fin sans rien écraser. Annulé ou en échec, l'export efface son fichier de travail : aucun fichier à
// moitié écrit, et l'original n'est jamais ouvert en écriture. Un profil à limite de poids passe par
// `limited_export.rs`.
//
// Le travail est long : l'appelant le lance sur un fil à part.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use super::encode_run::{Run, run_ffmpeg};
pub use super::export_error::ExportError;
use super::limited_export::{LimitedExport, limit_plan};
use super::output_check::check_output;
use super::pass_logs::{clean_leftover_passes, passes_root};
use super::retried_removal::remove_retrying;
use crate::features::captions::infrastructure::file_flags::set_hidden;
use crate::features::export::domain::export_choice::ExportSource;
use crate::features::export::domain::export_name::ExportName;
use crate::features::export::domain::ffmpeg_arguments::export_arguments;
use crate::features::export::domain::profile_settings::ExportRecipe;
use crate::features::export::domain::weight_limit::BitratePlan;
use crate::features::recording::finish::MoveRefused;
use crate::features::recording::infrastructure::system_context::videos_folder;
use crate::features::recording::infrastructure::video_folder::wouzz_folder;
use crate::features::recording::infrastructure::video_move::move_without_replacing;

/// Le renommage final peut buter sur un antivirus ou un indexeur qui regarde le fichier neuf.
const RENAME_ATTEMPTS: u32 = 20;
const RENAME_WAIT: Duration = Duration::from_millis(500);

/// Le fichier à lire selon le choix, contrôlé au moment de partir : la version sous-titrée a pu être
/// supprimée pendant que la fenêtre de choix était ouverte.
pub fn source_file(
    source: ExportSource,
    original: PathBuf,
    subtitled: Option<PathBuf>,
) -> Result<PathBuf, ExportError> {
    let (file, missing) = match source {
        ExportSource::Original => (Some(original), ExportError::VideoNotFound),
        ExportSource::Subtitled => (subtitled, ExportError::SubtitledNotFound),
    };
    file.filter(|path| path.is_file()).ok_or(missing)
}

/// Ce qu'on donne à l'export : de quoi demander l'arrêt, et où dire l'avancement (0 à 99).
pub struct ExportControl {
    pub cancel: Arc<AtomicBool>,
    pub progress: Box<dyn FnMut(u8) + Send>,
    /// Où créer le dossier des journaux de passe d'un export limité en poids.
    pub passes_root: PathBuf,
}

impl ExportControl {
    /// Sans suivi ni arrêt : pour un appelant qui n'en a pas besoin.
    pub fn none() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            progress: Box::new(|_| {}),
            passes_root: passes_root(),
        }
    }
}

/// Le fichier de travail : effacé quand il sort de portée, sauf s'il a pris son nom final.
struct WorkFile(PathBuf);

impl Drop for WorkFile {
    fn drop(&mut self) {
        // Publié, ou jamais créé : absent, donc rien à faire.
        if remove_retrying(|| fs::remove_file(&self.0)).is_err() {
            log_failure("fichier de travail restant non effacé");
        }
    }
}

/// Crée `<nom> (<profil>).mp4` à côté de `video` avec ce `ffmpeg`. Rend le fichier créé.
pub fn export_video(
    ffmpeg: &Path,
    video: &Path,
    recipe: &ExportRecipe,
    control: ExportControl,
) -> Result<PathBuf, ExportError> {
    export_planned_video(ffmpeg, video, recipe, None, control)
}

/// Comme `export_video`, avec le débit déjà calculé pour la limite de poids : la vidéo n'est pas
/// mesurée deux fois. Sans `plan`, un profil à limite la mesure ici.
pub(super) fn export_planned_video(
    ffmpeg: &Path,
    video: &Path,
    recipe: &ExportRecipe,
    plan: Option<BitratePlan>,
    control: ExportControl,
) -> Result<PathBuf, ExportError> {
    let (target, part) = target_and_part(video, &recipe.label).ok_or(ExportError::VideoNotFound)?;
    let work_file = WorkFile(part);
    let cancel = Arc::clone(&control.cancel);
    let run = Encoding {
        ffmpeg,
        video,
        recipe,
        part: &work_file.0,
    };
    run.encode(plan, control)?;
    publish(&work_file.0, &target, &cancel)?;
    Ok(target)
}

/// Le nom libre de l'export et son fichier de travail ; `None` si la vidéo n'est plus là.
fn target_and_part(video: &Path, label: &str) -> Option<(PathBuf, PathBuf)> {
    if !video.is_file() {
        return None;
    }
    let folder = video.parent()?;
    let stem = video.file_stem()?.to_string_lossy();
    let is_taken = |name: &str| {
        folder.join(name).exists() || folder.join(ExportName::part_name(name)).exists()
    };
    let name = ExportName::free_name(&stem, label, &is_taken);
    Some((
        folder.join(&name),
        folder.join(ExportName::part_name(&name)),
    ))
}

/// Ce qu'un export encode, et vers quel fichier de travail.
struct Encoding<'a> {
    ffmpeg: &'a Path,
    video: &'a Path,
    recipe: &'a ExportRecipe,
    part: &'a Path,
}

impl Encoding<'_> {
    /// Écrit le fichier de travail, sous la limite de poids du profil s'il en a une.
    fn encode(
        &self,
        plan: Option<BitratePlan>,
        mut control: ExportControl,
    ) -> Result<(), ExportError> {
        let cancel = Arc::clone(&control.cancel);
        // Un nouvel essai repart de zéro : l'avancement annoncé ne recule pas pour autant.
        let mut announced = 0;
        let mut progress = |percent: u8| {
            if percent > announced {
                announced = percent;
                (control.progress)(percent);
            }
        };
        if let Some(limit) = self.recipe.limit {
            let plan = match plan {
                Some(plan) => plan,
                None => limit_plan(self.ffmpeg, self.video, self.recipe, limit, &cancel)?,
            };
            let limited = LimitedExport {
                ffmpeg: self.ffmpeg,
                video: self.video,
                part: self.part,
                recipe: self.recipe,
                passes_root: &control.passes_root,
                cancel: &cancel,
            };
            return limited.encode(plan, &mut progress);
        }
        let run = Run {
            arguments: export_arguments(self.recipe, self.video, self.part),
            folder: None,
            work_file: Some(self.part),
        };
        let finished = run_ffmpeg(self.ffmpeg, &run, &cancel, &mut progress)?;
        check_output(self.ffmpeg, self.video, self.part, finished, &cancel)
    }
}

/// Le fichier de travail prend son nom, sans écraser personne.
fn publish(part: &Path, target: &Path, cancel: &AtomicBool) -> Result<(), ExportError> {
    set_hidden(part, false);
    for attempt in 1..=RENAME_ATTEMPTS {
        // Annulé pendant l'attente (fenêtre fermée avec accord) : aucun fichier ne doit rester.
        if cancel.load(Ordering::Relaxed) {
            return Err(ExportError::Cancelled);
        }
        match move_without_replacing(part, target) {
            Ok(()) => return Ok(()),
            Err(MoveRefused::InUse) if attempt < RENAME_ATTEMPTS => thread::sleep(RENAME_WAIT),
            Err(_) => break,
        }
    }
    log_failure("renommage du fichier de travail impossible");
    Err(ExportError::CannotWrite)
}

/// Efface les fichiers de travail qu'un export interrompu (Wouzz quitté) a laissés dans ce dossier.
pub fn clean_leftover_exports(videos_folder: &Path) {
    let Ok(entries) = fs::read_dir(videos_folder) else {
        return;
    };
    for entry in entries.flatten() {
        let is_part = entry.file_name().to_str().is_some_and(ExportName::is_part);
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_part && is_file && fs::remove_file(entry.path()).is_err() {
            log_failure("fichier de travail restant non effacé");
        }
    }
}

/// Au lancement : nettoie le dossier habituel et celui choisi dans les Réglages, sur un fil à part (un
/// lecteur réseau injoignable ne doit pas geler le lancement).
pub fn clean_leftover_exports_in_background(chosen_folder: Option<PathBuf>) {
    let spawned = thread::Builder::new()
        .name("nettoyage-exports".to_string())
        .spawn(move || {
            clean_leftover_passes(&passes_root());
            let usual = videos_folder().map(|root| wouzz_folder(&root));
            for folder in usual.iter().chain(chosen_folder.iter()) {
                clean_leftover_exports(folder);
            }
        });
    if let Err(error) = spawned {
        log_failure(&format!("nettoyage impossible : {error}"));
    }
}

/// Seule la raison technique va au journal ; le créateur reçoit `ExportError::message`.
fn log_failure(reason: &str) {
    eprintln!("export : {reason}");
}
