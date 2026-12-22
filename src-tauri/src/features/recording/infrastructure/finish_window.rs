// Les fenêtres « finish-<n> » : la fin d'un enregistrement, une fenêtre par vidéo. Elle s'ouvre à
// l'arrêt (« Finalisation de la vidéo… »), passe à « prête » quand l'encodeur a fermé le fichier, puis
// laisse « Ouvrir » (lecteur par défaut de Windows) et « Afficher dans le dossier » (Explorateur).
// Son contenu est en React (`src/app/finish/`) ; ce fichier les crée et les protège de la capture.
// Leurs commandes (la page n'y donne jamais de chemin : le cœur connaît la vidéo) sont dans
// `finish_commands.rs`.
//
// Règle du projet : protégée AVANT d'être montrée (`ControlWindows::open_hidden`), jamais dans une vidéo.
// Focus donné seulement si Wouzz est au repos ; sinon activable dès qu'elle est prête (clavier : nom, Échap).

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent};

use super::control_windows::{Anchor, ControlWindows, WindowSpec};
use super::finish_folder::SystemVideoFolder;
use super::pc_sound_notes::PcSoundNotes;
use crate::features::captions::CaptionService;
use crate::features::captions::editing_session::CaptionOriginStore;
use crate::features::captions::jobs::{CaptionJobs, CaptionStatus};
use crate::features::captions::subtitled_versions::SubtitledVersions;
use crate::features::recording::finish::{FinishDesk, OpenRefused, VideoFolder};
use crate::features::recording::{
    FinishedVideo, RecordingControls, RecordingService, ScreenTarget,
};

pub(super) const FINISH_PREFIX: &str = "finish-";
/// Événement envoyé à la fenêtre quand l'encodeur a fermé le fichier : la vidéo est prête.
pub const EVENT_VIDEO_READY: &str = "video-ready";
/// Événement envoyé à la fenêtre quand l'état des sous-titres de sa vidéo change.
pub const EVENT_CAPTIONS: &str = "captions-changed";
/// L'avancement de la version sous-titrée (0 à 100), annoncé à la fenêtre qui la crée.
pub const EVENT_SUBTITLED_PROGRESS: &str = "subtitled-progress";

// La fenêtre épouse la carte de la maquette : 30 rem (480 px) de large, sans marge transparente (une
// marge bloquerait les clics sur ce qu'elle recouvre). La hauteur de départ contient l'état le plus
// haut (vidéo introuvable) ; la page mesure sa carte et la ramène à sa hauteur (`fit_finish_window`).
pub(super) const FINISH_WIDTH: f64 = 480.0;
const FINISH_HEIGHT: f64 = 480.0;
/// Espace entre le haut de l'écran et la carte (points logiques).
const TOP_GAP: f64 = 16.0;

/// Adaptateur Tauri des fenêtres de fin ; il enveloppe `ControlWindows` (compte à rebours, barre)
/// pour lequel il ne change rien. Une copie est gérée par Tauri : les commandes y trouvent les vidéos.
#[derive(Clone)]
pub struct FinishWindows {
    controls: ControlWindows,
    pub(super) desk: Arc<FinishDesk>,
    pub(super) folder: Arc<SystemVideoFolder>,
    /// Les transcriptions : la fenêtre en lit l'état et peut les annuler.
    pub(super) captions: CaptionJobs,
    /// Les transcriptions de départ des sous-titres : elles suivent le renommage de la vidéo.
    pub(super) origin: Arc<dyn CaptionOriginStore>,
    /// Le service de transcription : génère les sous-titres d'une vidéo qui n'en a pas.
    pub(super) caption_service: CaptionService,
    /// Les versions sous-titrées créées depuis ces fenêtres.
    pub(super) subtitled: SubtitledVersions,
    /// Les vidéos qui portent le son du PC.
    pub(super) pc_sound: PcSoundNotes,
}

impl FinishWindows {
    /// `origin` : les transcriptions de départ, partagées avec l'éditeur des sous-titres (une seule instance).
    pub fn new(
        controls: ControlWindows,
        caption_service: CaptionService,
        origin: Arc<dyn CaptionOriginStore>,
    ) -> Self {
        let folder = SystemVideoFolder {
            app: controls.app.clone(),
        };
        let desk = Arc::new(FinishDesk::default());
        let captions = caption_service.jobs().clone();
        captions.set_listener(captions_listener(controls.app.clone(), Arc::clone(&desk)));
        Self {
            controls,
            desk,
            folder: Arc::new(folder),
            captions,
            origin,
            caption_service,
            subtitled: SubtitledVersions::default(),
            pc_sound: PcSoundNotes::default(),
        }
    }

    /// La vidéo de la fenêtre de fin de ce nom (`finish-3`) : son numéro et son fichier d'aujourd'hui
    /// (il suit les renommages). Pour l'éditeur des sous-titres : le nom vient de Tauri, jamais de la page.
    pub fn video_of_window(&self, label: &str) -> Option<(u32, PathBuf)> {
        let id = video_id_of(label)?;
        Some((id, self.desk.current_path(id)?))
    }

    /// Le fichier de la vidéo de cette fenêtre de fin ; `None` si la fenêtre est fermée.
    pub fn current_video(&self, id: u32) -> Option<PathBuf> {
        self.desk.current_path(id)
    }

    /// La vidéo de cette fenêtre de fin, à condition qu'elle soit prête (pour l'export) : son numéro et
    /// son fichier d'aujourd'hui.
    pub fn ready_video_of_window(&self, label: &str) -> Option<(u32, PathBuf)> {
        self.video_of_window(label)
            .filter(|(id, _)| self.desk.is_ready(*id))
    }

    /// Une version sous-titrée est en cours de création depuis cette fenêtre.
    pub fn is_creating_subtitled(&self, id: u32) -> bool {
        self.subtitled.is_creating(id)
    }

    /// La version sous-titrée créée depuis cette fenêtre, tant que son fichier est là.
    pub fn subtitled_video(&self, id: u32) -> Option<PathBuf> {
        self.subtitled
            .created_path(id)
            .filter(|path| path.is_file())
    }

    /// Ouvre un fichier que le cœur a créé, dans le lecteur par défaut.
    pub fn open_file(&self, path: &Path) -> Result<(), OpenRefused> {
        self.folder.open(path)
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
        lower_from_top(&window, monitor.scale_factor());
        // Une fenêtre qui ne s'active pas : un nouvel enregistrement garde le focus de l'écran filmé.
        window
            .set_focusable(false)
            .map_err(|error| format!("fenêtre de fin : {error}"))?;
        let desk = Arc::clone(&self.desk);
        let captions = self.captions.clone();
        let subtitled = self.subtitled.clone();
        let pc_sound = self.pc_sound.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                // La transcription continue ; celle d'une création (T44) s'arrête avec la fenêtre.
                if let Some(recorded) = desk.recorded_path(id) {
                    if subtitled.cancel(id) {
                        captions.cancel(&recorded);
                    }
                    captions.release(&recorded);
                }
                subtitled.forget(id);
                pc_sound.forget(id);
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

    /// Quand la vidéo est prête et la fenêtre montrée : la rend activable, puis lui donne le focus
    /// si Wouzz est au repos. Pendant un arrêt ou un démarrage, elle reste sans focus (jamais de vol
    /// de focus à l'écran filmé) mais activable. Attend la fin d'un arrêt ou d'un démarrage : à
    /// lancer hors du fil principal.
    fn claim_focus(&self, id: u32) {
        let Some(window) = self.controls.app.get_webview_window(&window_label(id)) else {
            return;
        };
        if !self.desk.is_ready(id) || !window.is_visible().unwrap_or(false) {
            return;
        }
        let _ = window.set_focusable(true);
        let is_busy = self
            .controls
            .app
            .try_state::<RecordingService>()
            .is_some_and(|service| service.is_busy_waiting());
        if !is_busy {
            let _ = window.set_focus();
        }
    }

    /// Fin d'un arrêt : toutes les fenêtres de fin encore ouvertes et prêtes deviennent activables
    /// (celle de la vidéo qui vient de finir, mais aussi une plus ancienne restée sans focus).
    fn make_ready_windows_activable(&self) {
        for (label, window) in self.controls.app.webview_windows() {
            let is_ready = video_id_of(&label).is_some_and(|id| self.desk.is_ready(id));
            if is_ready && window.is_visible().unwrap_or(false) {
                let _ = window.set_focusable(true);
            }
        }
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

    fn set_system_sound(&self, is_recorded: bool) {
        self.pc_sound.announce(is_recorded);
        self.controls.set_system_sound(is_recorded);
    }

    fn set_pause(&self, is_paused: bool, recorded: Duration) {
        self.controls.set_pause(is_paused, recorded);
    }

    fn run_resume_countdown(&self, screen: ScreenTarget) {
        self.controls.run_resume_countdown(screen);
    }

    /// L'ouverture d'une fenêtre se fait sur un fil à part : l'arrêt n'attend pas son affichage.
    fn show_finish(&self, video: FinishedVideo, screen: ScreenTarget) -> Option<u32> {
        let id = self.desk.register(video);
        self.pc_sound.note_video(id);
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
        thread::spawn(move || {
            this.claim_focus(id);
            this.make_ready_windows_activable();
        });
    }
}

/// Le rappel du registre des transcriptions : l'état part vers la fenêtre de la vidéo, s'il y en a une
/// (sinon elle le lira à son ouverture).
fn captions_listener(
    app: AppHandle,
    desk: Arc<FinishDesk>,
) -> crate::features::captions::jobs::Listener {
    Box::new(move |video: &Path, status: &CaptionStatus| {
        if let Some(id) = desk.id_of_recorded(video) {
            let _ = app.emit_to(window_label(id).as_str(), EVENT_CAPTIONS, *status);
        }
    })
}

pub(super) fn window_label(id: u32) -> String {
    format!("{FINISH_PREFIX}{id}")
}

/// Le numéro d'une vidéo d'après le nom de sa fenêtre (`finish-3` donne 3).
pub fn video_id_of(label: &str) -> Option<u32> {
    label.strip_prefix(FINISH_PREFIX)?.parse().ok()
}

/// Descend la fenêtre de `TOP_GAP` sous le bord haut de l'écran : la carte ne colle pas au bord.
fn lower_from_top(window: &WebviewWindow, scale: f64) {
    if let Ok(position) = window.outer_position() {
        let gap = (TOP_GAP * scale).round() as i32;
        let _ = window.set_position(PhysicalPosition::new(position.x, position.y + gap));
    }
}

/// Seule la raison technique va au journal ; le créateur lit un message sans chemin ni erreur brute.
pub(super) fn log_failure(reason: &str) {
    eprintln!("fenêtre de fin : {reason}");
}
