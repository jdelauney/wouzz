// Les commandes d'export que la fenêtre de fin appelle : « Exporter… », « Annuler », « Ouvrir la vidéo
// exportée ». Elles ne reçoivent aucun chemin de la page : le cœur retrouve la vidéo par le nom de la
// fenêtre (`finish-<n>`), et toute autre fenêtre est refusée.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{Emitter, Manager, State, WindowEvent};

use super::export_profiles_store::ExportProfilesStore;
use super::export_video::{ExportControl, ExportError, export_planned_video, source_file};
use super::export_window::{ChoiceDialog, ChoiceQuestion, ExportChoiceWindow};
use super::ffmpeg_download::FfmpegInstaller;
use super::ffmpeg_locator::FfmpegLocator;
use super::limit_check::until_accepted;
use super::limited_export::limit_plan;
use super::pass_logs::passes_root;
use crate::features::export::domain::export_choice::ExportChoice;
use crate::features::export::domain::export_profile::ExportProfile;
use crate::features::export::domain::profile_settings::ExportRecipe;
use crate::features::export::domain::weight_limit::BitratePlan;
use crate::features::export::export_jobs::ExportJobs;
use crate::features::recording::infrastructure::finish_window::{FinishWindows, video_id_of};
use crate::features::settings::SettingsService;

/// L'avancement de l'export, annoncé à la fenêtre qui l'a lancé.
const EVENT_EXPORT_PROGRESS: &str = "export-progress";
/// La fenêtre de fin doit demander s'il faut annuler l'export avant de se fermer.
const EVENT_CLOSE_REQUESTED: &str = "export-close-requested";
const NOT_A_FINISH_WINDOW: &str = "Cette fenêtre ne permet pas d'exporter une vidéo.";
const ALREADY_EXPORTING: &str =
    "Un export est déjà en cours ou en préparation : attendez sa fin, ou annulez-le.";
const CHOICE_NOT_SHOWN: &str = "Le choix du profil n'a pas pu s'ouvrir. Réessayez.";

/// Ce que « Exporter… » a donné.
#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum ExportOutcome {
    /// Le créateur a refermé le choix : rien n'a été lancé.
    Dismissed,
    Cancelled,
    Exported {
        file_name: String,
        /// `None` si un des deux fichiers n'a pas pu être mesuré.
        weight: Option<ExportWeight>,
    },
}

/// Les poids à comparer : celui de l'export et celui de la vidéo réellement exportée.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportWeight {
    exported_bytes: u64,
    source_bytes: u64,
}

#[derive(Clone, Serialize)]
struct ExportProgress {
    profile: String,
    percent: u8,
}

/// « Exporter… » : ouvre le choix du profil (et propose l'outil d'export s'il manque), puis écrit `<nom> (<profil>).mp4` à côté de la vidéo.
#[tauri::command]
pub async fn export_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    exports: State<'_, ExportJobs>,
) -> Result<ExportOutcome, String> {
    let (id, _) = finish
        .ready_video_of_window(window.label())
        .ok_or_else(|| ExportError::VideoNotFound.message().to_string())?;
    if finish.is_creating_subtitled(id) {
        return Err("Attendez la fin de la version sous-titrée, ou annulez-la.".into());
    }
    let Some(cancel) = exports.begin(id) else {
        window.state::<ExportChoiceWindow>().bring_to_front();
        return Err(ALREADY_EXPORTING.into());
    };
    let job = ExportRequest {
        id,
        window,
        finish: finish.inner().clone(),
        cancel,
    };
    // Le choix s'attend et l'encodage dure : tout se passe sur un fil de travail.
    let exported = tauri::async_runtime::spawn_blocking(move || job.run())
        .await
        .unwrap_or_else(|_| Err(ExportError::Failed.message().to_string()));
    let created = exported.as_ref().ok().and_then(|(_, path)| path.clone());
    exports.finish(id, created);
    exported.map(|(outcome, _)| outcome)
}

/// Un export demandé par une fenêtre de fin, qui tient la place jusqu'à sa fin.
struct ExportRequest {
    id: u32,
    window: tauri::Window,
    finish: FinishWindows,
    cancel: Arc<AtomicBool>,
}

/// Ce qu'un choix accepté donne à l'encodage.
struct Prepared {
    ffmpeg: PathBuf,
    /// Le débit à viser sous la limite de poids ; `None` sans limite.
    plan: Option<BitratePlan>,
}

impl ExportRequest {
    /// Rend ce qui s'est passé et le fichier créé, ou un message pour le créateur.
    fn run(self) -> Result<(ExportOutcome, Option<PathBuf>), String> {
        let dialog = self.open_choice()?;
        let Some(choice) = dialog.choice() else {
            return Ok((ExportOutcome::Dismissed, None));
        };
        match self.export(choice, dialog) {
            Ok(Some((path, weight))) => {
                let file_name = path
                    .file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
                Ok((ExportOutcome::Exported { file_name, weight }, Some(path)))
            }
            Ok(None) => Ok((ExportOutcome::Dismissed, None)),
            Err(ExportError::Cancelled) => Ok((ExportOutcome::Cancelled, None)),
            Err(error) => Err(error.message().to_string()),
        }
    }

    fn open_choice(&self) -> Result<ChoiceDialog, String> {
        let last_used = self.window.state::<SettingsService>().last_export_profile();
        // Des profils illisibles n'empêchent pas d'exporter avec les fournis.
        let book = self
            .window
            .state::<ExportProfilesStore>()
            .load()
            .unwrap_or_else(|error| {
                eprintln!("export : profils personnels non lus : {error}");
                Default::default()
            });
        let question = ChoiceQuestion {
            selected: book.preselected(last_used.as_deref()).id,
            book,
            has_subtitled: self.finish.subtitled_video(self.id).is_some(),
            last_limit: self.window.state::<SettingsService>().last_export_limit(),
        };
        self.window
            .state::<ExportChoiceWindow>()
            .open(self.window.label(), question, Arc::clone(&self.cancel))
            .map_err(|reason| {
                eprintln!("export : choix du profil : {reason}");
                CHOICE_NOT_SHOWN.to_string()
            })
    }

    /// `Ok(None)` : le créateur a renoncé, à l'outil ou après un refus de sa limite. La fenêtre du choix
    /// reste ouverte tant que l'outil manque ou que la limite n'est pas acceptée.
    fn export(
        &self,
        choice: ExportChoice,
        dialog: ChoiceDialog,
    ) -> Result<Option<(PathBuf, Option<ExportWeight>)>, ExportError> {
        let accepted = until_accepted(
            choice,
            |choice| self.prepare(choice, &dialog),
            |refusal| dialog.choice_after_refusal(refusal),
        )?;
        let Some((choice, Some(prepared))) = accepted else {
            return Ok(None);
        };
        drop(dialog);
        self.encode(&prepared, &choice).map(Some)
    }

    /// Tout ce qui précède l'encodage ; `None` sans outil. L'outil est cherché à chaque choix.
    fn prepare(
        &self,
        choice: &ExportChoice,
        dialog: &ChoiceDialog,
    ) -> Result<Option<Prepared>, ExportError> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(ExportError::Cancelled);
        }
        // Une vidéo disparue se dit avant de proposer un téléchargement.
        self.source_of(choice)?;
        self.remember(&choice.profile_id);
        let Some(ffmpeg) = self.tool(dialog)? else {
            return Ok(None);
        };
        let plan = match choice.recipe.limit {
            Some(limit) => {
                dialog.show_checking();
                let source = self.source_of(choice)?;
                let recipe = &choice.recipe;
                Some(limit_plan(&ffmpeg, &source, recipe, limit, &self.cancel)?)
            }
            None => None,
        };
        Ok(Some(Prepared { ffmpeg, plan }))
    }

    /// Le `ffmpeg` du PC, sinon celui que le créateur accepte de télécharger ; `None` s'il renonce à le
    /// télécharger.
    fn tool(&self, dialog: &ChoiceDialog) -> Result<Option<PathBuf>, ExportError> {
        let installed = FfmpegLocator::for_app().find(&self.cancel);
        // Le créateur a pu renoncer pendant la recherche : rien ne part, même avec un outil trouvé.
        if self.cancel.load(Ordering::Relaxed) {
            return Err(ExportError::Cancelled);
        }
        Ok(installed.or_else(|| dialog.install_tool(&FfmpegInstaller::for_app())))
    }

    /// Encode la vidéo choisie et compare les poids.
    fn encode(
        &self,
        prepared: &Prepared,
        choice: &ExportChoice,
    ) -> Result<(PathBuf, Option<ExportWeight>), ExportError> {
        // Relue après la mesure : renommée entre-temps, la vidéo est suivie. Si son contenu a changé,
        // le pesage du fichier avant publication garde la limite.
        let source = self.source_of(choice)?;
        let source_bytes = file_size(&source);
        self.window.state::<ExportJobs>().start_encoding(self.id);
        announce(&self.window, &choice.recipe.label, 0);
        let control = self.control(&choice.recipe);
        let Prepared { ffmpeg, plan } = prepared;
        let exported = export_planned_video(ffmpeg, &source, &choice.recipe, *plan, control)?;
        self.remember_limit(choice);
        let weight =
            source_bytes
                .zip(file_size(&exported))
                .map(|(source_bytes, exported_bytes)| ExportWeight {
                    exported_bytes,
                    source_bytes,
                });
        Ok((exported, weight))
    }

    fn source_of(&self, choice: &ExportChoice) -> Result<PathBuf, ExportError> {
        let original = self
            .finish
            .current_video(self.id)
            .ok_or(ExportError::VideoNotFound)?;
        source_file(
            choice.source,
            original,
            self.finish.subtitled_video(self.id),
        )
    }

    /// Un profil non mémorisé n'empêche pas l'export.
    fn remember(&self, profile_id: &str) {
        let settings = self.window.state::<SettingsService>();
        if let Err(error) = settings.save_last_export_profile(profile_id) {
            eprintln!("export : dernier profil non gardé : {error}");
        }
    }

    /// La limite de « Taille maximale » qui a donné un fichier préremplit le prochain export.
    fn remember_limit(&self, choice: &ExportChoice) {
        let Some(limit) = choice.recipe.limit else {
            return;
        };
        if choice.profile_id != ExportProfile::MAX_SIZE.id {
            return;
        }
        let settings = self.window.state::<SettingsService>();
        if let Err(error) = settings.save_last_export_limit(limit.megabytes()) {
            eprintln!("export : dernière limite non gardée : {error}");
        }
    }

    fn control(&self, recipe: &ExportRecipe) -> ExportControl {
        let window = self.window.clone();
        let label = recipe.label.clone();
        ExportControl {
            cancel: Arc::clone(&self.cancel),
            progress: Box::new(move |percent| announce(&window, &label, percent)),
            passes_root: passes_root(),
        }
    }
}

fn file_size(path: &Path) -> Option<u64> {
    fs::metadata(path).ok().map(|data| data.len())
}

fn announce(window: &tauri::Window, label: &str, percent: u8) {
    let progress = ExportProgress {
        profile: label.to_string(),
        percent,
    };
    let _ = window.emit_to(window.label(), EVENT_EXPORT_PROGRESS, progress);
}

/// « Annuler » : l'export s'arrête, son fichier de travail est effacé, la vidéo reste intacte.
#[tauri::command]
pub fn cancel_export(window: tauri::Window, exports: State<'_, ExportJobs>) {
    if let Some(id) = video_id_of(window.label()) {
        exports.cancel(id);
    }
}

/// « Annuler l'export et fermer », après la question : la fenêtre se ferme, ce qui arrête l'export et
/// efface son fichier de travail. Fini entre-temps, le fichier exporté reste.
#[tauri::command]
pub fn cancel_export_and_close(window: tauri::Window, exports: State<'_, ExportJobs>) {
    if let Some(id) = video_id_of(window.label()) {
        exports.cancel(id);
        if window.destroy().is_err() {
            eprintln!("export : fenêtre de fin non fermée");
        }
    }
}

/// Pendant l'encodage, fermer la fenêtre de fin attend l'accord du créateur : sa page est invitée à
/// poser la question et l'export continue. Rend `true` si la fermeture doit être retenue.
pub fn holds_closing(app: &tauri::AppHandle, label: &str) -> bool {
    let is_encoding = video_id_of(label)
        .zip(app.try_state::<ExportJobs>())
        .is_some_and(|(id, exports)| exports.is_encoding(id));
    if is_encoding && app.emit_to(label, EVENT_CLOSE_REQUESTED, ()).is_err() {
        eprintln!("export : question de fermeture non envoyée");
    }
    is_encoding
}

/// « Ouvrir la vidéo exportée », dans le lecteur par défaut.
#[tauri::command]
pub async fn open_exported_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    exports: State<'_, ExportJobs>,
) -> Result<(), String> {
    let id = video_id_of(window.label()).ok_or(NOT_A_FINISH_WINDOW)?;
    let path = exports
        .exported_path(id)
        .filter(|path| path.is_file())
        .ok_or("La vidéo exportée est introuvable.")?;
    finish.open_file(&path).map_err(|_| {
        "Windows n'a pas pu ouvrir la vidéo. Vérifiez qu'un lecteur vidéo est installé.".to_string()
    })
}

/// Les événements des fenêtres de fin qui touchent à l'export. Alt + F4 pendant un encodage est retenu ;
/// « Quitter Wouzz » et l'arrêt de Windows ne passent pas par là. Une fenêtre détruite annule son export
/// (et referme son choix du profil) : son numéro vient de son nom, la vidéo pouvant déjà être oubliée.
pub fn on_window_event(app: &tauri::AppHandle, label: &str, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } if holds_closing(app, label) => api.prevent_close(),
        WindowEvent::Destroyed => {
            if let (Some(id), Some(exports)) = (video_id_of(label), app.try_state::<ExportJobs>()) {
                exports.forget(id);
            }
        }
        _ => {}
    }
}
