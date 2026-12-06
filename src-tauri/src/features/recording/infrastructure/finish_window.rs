// Les fenêtres « finish-<n> » : la fin d'un enregistrement, une fenêtre par vidéo. Elle s'ouvre à
// l'arrêt (« Finalisation de la vidéo… »), passe à « prête » quand l'encodeur a fermé le fichier, puis
// laisse « Ouvrir » (lecteur par défaut de Windows) et « Afficher dans le dossier » (Explorateur).
// Son contenu est en React (`src/app/finish/`) ; ce fichier les crée, les protège de la capture, et
// porte les commandes, que la page appelle sans jamais donner de chemin : le cœur connaît la vidéo.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; la fenêtre de fin n'apparaît jamais dans une vidéo. Elle ne prend
// pas le focus tant qu'une autre prise est en cours ou démarre : on ne la rend active que si Wouzz
// est au repos.

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;
use std::thread;

use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_opener::OpenerExt;

use super::control_windows::{Anchor, ControlWindows, WindowSpec};
use super::video_move::move_without_replacing;
use crate::features::recording::finish::{
    FinishDesk, MoveRefused, OpenRefused, VideoFolder, VideoView,
};
use crate::features::recording::{
    FinishedVideo, RecordingControls, RecordingService, ScreenTarget,
};

const FINISH_PREFIX: &str = "finish-";
/// Événement envoyé à la fenêtre quand l'encodeur a fermé le fichier : la vidéo est prête.
pub const EVENT_VIDEO_READY: &str = "video-ready";

// La carte de la maquette fait 30 rem (480 px) de large ; 16 px de marge transparente de chaque côté
// laissent respirer l'ombre. La hauteur contient l'état le plus haut (vidéo introuvable).
const FINISH_WIDTH: f64 = 512.0;
const FINISH_HEIGHT: f64 = 480.0;

/// L'adaptateur Windows de `VideoFolder` : le lecteur et l'Explorateur de Windows, par le plugin opener.
pub struct SystemVideoFolder {
    app: AppHandle,
}

impl VideoFolder for SystemVideoFolder {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn open(&self, path: &Path) -> Result<(), OpenRefused> {
        let target = path.to_string_lossy().into_owned();
        self.app
            .opener()
            .open_path(target, None::<&str>)
            .map_err(|error| refused(&format!("ouverture : {error}")))
    }

    fn reveal(&self, path: &Path) -> Result<(), OpenRefused> {
        self.app
            .opener()
            .reveal_item_in_dir(path)
            .map_err(|error| refused(&format!("affichage dans le dossier : {error}")))
    }

    fn move_without_replacing(&self, from: &Path, to: &Path) -> Result<(), MoveRefused> {
        move_without_replacing(from, to)
    }
}

/// Adaptateur Tauri des fenêtres de fin ; il enveloppe `ControlWindows` (compte à rebours, barre)
/// pour lequel il ne change rien. Une copie est gérée par Tauri : les commandes y trouvent les vidéos.
#[derive(Clone)]
pub struct FinishWindows {
    controls: ControlWindows,
    desk: Arc<FinishDesk>,
    folder: Arc<SystemVideoFolder>,
}

impl FinishWindows {
    pub fn new(controls: ControlWindows) -> Self {
        let folder = SystemVideoFolder {
            app: controls.app.clone(),
        };
        Self {
            controls,
            desk: Arc::new(FinishDesk::default()),
            folder: Arc::new(folder),
        }
    }

    /// Ouvre la fenêtre cachée, protégée, puis la montre sans lui donner le focus.
    fn open_window(&self, id: u32, screen: ScreenTarget) -> Result<(), String> {
        let monitor = self
            .controls
            .target_monitor(screen)
            .ok_or("aucun écran trouvé pour la fenêtre de fin")?;
        let spec = WindowSpec {
            label: Cow::Owned(window_label(id)),
            width: FINISH_WIDTH,
            height: FINISH_HEIGHT,
            anchor: Anchor::TopCenter,
            is_interactive: true,
        };
        let window = self.controls.open_hidden(&spec, &monitor)?;
        // Une fenêtre qui ne s'active pas : un nouvel enregistrement garde le focus de l'écran filmé.
        window
            .set_focusable(false)
            .map_err(|error| format!("fenêtre de fin : {error}"))?;
        let desk = Arc::clone(&self.desk);
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                desk.forget(id);
            }
        });
        self.controls.show_when_ready(&window, &spec.label)?;
        // La vidéo n'a pas pu être terminée pendant le chargement : pas de fenêtre qui promette.
        if !self.desk.is_known(id) {
            let _ = window.destroy();
            return Ok(());
        }
        self.claim_focus(id);
        Ok(())
    }

    /// Rend la fenêtre active si la vidéo est prête, la fenêtre montrée et Wouzz au repos. Attend
    /// la fin d'un arrêt ou d'un démarrage : à lancer hors du fil principal.
    fn claim_focus(&self, id: u32) {
        let app = &self.controls.app;
        let Some(window) = app.get_webview_window(&window_label(id)) else {
            return;
        };
        if !self.desk.is_ready(id) || !window.is_visible().unwrap_or(false) {
            return;
        }
        if app
            .try_state::<RecordingService>()
            .is_some_and(|service| service.is_busy_waiting())
        {
            return;
        }
        let _ = window.set_focusable(true);
        let _ = window.set_focus();
    }
}

impl RecordingControls for FinishWindows {
    fn run_countdown(&self, screen: ScreenTarget) {
        self.controls.run_countdown(screen);
    }

    fn show_bar(&self) {
        self.controls.show_bar();
    }

    fn close_windows(&self) {
        self.controls.close_windows();
    }

    fn set_voice(&self, has_voice: bool) {
        self.controls.set_voice(has_voice);
    }

    /// L'ouverture d'une fenêtre se fait sur un fil à part : l'arrêt n'attend pas son affichage.
    fn show_finish(&self, video: FinishedVideo, screen: ScreenTarget) -> Option<u32> {
        let id = self.desk.register(video);
        let this = self.clone();
        thread::spawn(move || {
            if let Err(reason) = this.open_window(id, screen) {
                // Sans fenêtre protégée, pas de fenêtre : la vidéo est dans son dossier, c'est l'essentiel.
                log_failure(&reason);
                this.desk.forget(id);
            }
        });
        Some(id)
    }

    fn video_finalized(&self, id: u32, is_ready: bool) {
        let label = window_label(id);
        if !is_ready {
            // La vidéo n'a pas pu être terminée : l'icône le dit déjà, pas de fenêtre qui promette.
            self.desk.forget(id);
            if let Some(window) = self.controls.app.get_webview_window(&label) {
                let _ = window.destroy();
            }
            return;
        }
        self.desk.mark_ready(id);
        // La fenêtre peut ne pas être encore chargée : elle relit l'état quand elle l'est.
        let _ = self
            .controls
            .app
            .emit_to(label.as_str(), EVENT_VIDEO_READY, id);
        let this = self.clone();
        thread::spawn(move || this.claim_focus(id));
    }
}

fn window_label(id: u32) -> String {
    format!("{FINISH_PREFIX}{id}")
}

/// Le numéro de la vidéo de la fenêtre. Il vient du nom que Tauri a donné à la fenêtre, jamais de
/// ce que la page envoie : une autre fenêtre ne peut pas agir sur une vidéo.
fn video_id(window: &tauri::Window) -> Option<u32> {
    window.label().strip_prefix(FINISH_PREFIX)?.parse().ok()
}

/// Ce que la fenêtre affiche : nom, durée, état. `None` hors d'une fenêtre de fin.
#[tauri::command]
pub fn finish_video(window: tauri::Window, finish: State<'_, FinishWindows>) -> Option<VideoView> {
    let id = video_id(&window)?;
    finish.desk.view(id, finish.folder.as_ref())
}

/// « Ouvrir » : la vidéo se lit dans le lecteur par défaut. L'erreur est un message pour le créateur.
#[tauri::command]
pub async fn open_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .open(id, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Renommer » : le nom tapé par le créateur (sans extension). Le cœur le revérifie et construit
/// lui-même le fichier visé ; la page ne donne jamais de chemin. Rend la vidéo à jour, ou la raison
/// du refus en français : la vidéo garde alors son ancien nom.
#[tauri::command]
pub async fn rename_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    name: String,
) -> Result<VideoView, String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .rename(id, &name, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Afficher dans le dossier » : l'Explorateur s'ouvre sur la vidéo, sélectionnée.
#[tauri::command]
pub async fn reveal_finished_video(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .reveal(id, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Ouvrir le dossier Vidéos\Wouzz » : ce qui reste quand la vidéo a disparu.
#[tauri::command]
pub async fn open_videos_folder(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
) -> Result<(), String> {
    let id = video_id(&window).ok_or_else(not_a_finish_window)?;
    finish
        .desk
        .open_folder(id, finish.folder.as_ref())
        .map_err(|error| error.message())
}

/// « Fermer », la croix ou Échap : la fenêtre se ferme, la vidéo reste dans son dossier.
#[tauri::command]
pub fn close_finish(window: tauri::Window) {
    if video_id(&window).is_some() {
        let _ = window.destroy();
    }
}

fn not_a_finish_window() -> String {
    "Cette fenêtre ne correspond pas à une vidéo.".to_string()
}

/// Seule la raison technique va au journal ; le créateur lit un message sans chemin ni erreur brute.
fn log_failure(reason: &str) {
    eprintln!("fenêtre de fin : {reason}");
}

fn refused(reason: &str) -> OpenRefused {
    log_failure(reason);
    OpenRefused
}
