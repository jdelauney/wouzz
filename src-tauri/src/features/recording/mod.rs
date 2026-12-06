// Enregistrement de l'écran en vidéo MP4. Le domaine (nom des vidéos, format, états) ne dépend ni
// de Windows ni du système de fichiers ; la capture et les dossiers sont dans `infrastructure`.

use std::path::PathBuf;

pub use domain::recording_state::RecordingState;
pub use domain::video_naming::LocalMoment;
pub use session::{
    RecordingSession, SessionError, SharedRecording, ToggleOutcome, finish_recording,
    stop_recording, toggle_recording,
};

pub mod domain {
    pub mod recording_state;
    pub mod video_format;
    pub mod video_naming;
}

pub mod infrastructure {
    pub mod control_windows;
    pub mod frame_scaler;
    pub mod screen_recorder;
    pub mod system_context;
    pub mod video_folder;
}

pub mod session;

/// L'écran à enregistrer, choisi UNE fois au moment de « Démarrer » : le compte à rebours, la barre
/// et la capture s'y rapportent tous, même si le curseur change d'écran pendant le 3-2-1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenTarget {
    /// Poignée Windows de l'écran (`HMONITOR`), pour la capture.
    pub handle: isize,
    /// Coin haut-gauche dans le bureau virtuel, en pixels physiques (place les fenêtres de contrôle).
    pub left: i32,
    pub top: i32,
    /// Taille physique de l'écran.
    pub width: u32,
    pub height: u32,
}

/// Ce qui peut empêcher un enregistreur de faire son travail. Le détail technique va au journal,
/// jamais au créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecorderError {
    /// La capture n'a pas pu démarrer.
    Start,
    /// Le fichier n'a pas pu être clos proprement.
    Finish,
    AlreadyRunning,
    NotRunning,
}

/// Ce qu'un enregistreur sait faire ; l'adaptateur Windows est `ScreenRecorder`, les tests
/// utilisent une doublure.
pub trait Recorder: Send {
    /// Commence à enregistrer cet écran dans ce fichier (déjà créé, vide).
    fn start(&mut self, file: PathBuf, screen: ScreenTarget) -> Result<(), RecorderError>;
    /// Arrête et clôt le fichier : la vidéo est lisible au retour.
    fn stop(&mut self) -> Result<(), RecorderError>;
}

/// Les fenêtres de contrôle d'un enregistrement (compte à rebours, barre). Elles sont
/// exclues de la capture : le créateur les voit, jamais la vidéo. L'adaptateur Tauri est
/// `ControlWindows` ; les tests utilisent une doublure.
pub trait RecordingControls: Send + Sync {
    /// Prépare la barre (cachée) puis affiche « 3, 2, 1 » au centre de cet écran ; rend la main à
    /// la fin du compte à rebours, quand la capture peut démarrer.
    fn run_countdown(&self, screen: ScreenTarget);
    /// La capture tourne : montre la barre et lance son chrono.
    fn show_bar(&self);
    /// Ferme le compte à rebours et la barre (arrêt, ou démarrage qui n'a pas abouti).
    fn close_windows(&self);
}
