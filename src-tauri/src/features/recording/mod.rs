// Enregistrement de l'écran en vidéo MP4. Le domaine (nom des vidéos, format, états) ne dépend ni
// de Windows ni du système de fichiers ; la capture et les dossiers sont dans `infrastructure`.

use std::path::{Path, PathBuf};
use std::time::Duration;

pub use capture_watch::CaptureWatch;
pub use disk_guard::{DiskFull, DiskGuard, DiskWatch, OnFull};
pub use domain::av_clock::AvClock;
pub use domain::finished_video::{FinishedVideo, VideoState};
pub use domain::microphone_choice::{
    ChoiceRefused, MicrophoneChoice, MicrophoneEntry, MicrophoneOption, MicrophoneState,
};
pub use domain::notice::Notice;
pub use domain::recorded_time::RecordedTime;
pub use domain::recording_state::{DiskLimits, RecordingState};
pub use domain::system_sound_option::{SystemSoundOption, SystemSoundState};
pub use domain::video_naming::LocalMoment;
pub use microphone_gate::{
    MicChoice, MicStatus, MicrophoneGate, MicrophoneProbe, MicrophonePrompt, VoicePlan,
};
pub use mixing_sink::MixingSink;
pub use recording_service::{FolderSource, RecordingService, StopAction, ToggleOutcome};
pub use session::{RecordingSession, SessionError, StartContext};
pub use shared_recording::SharedRecording;
pub use voice_feed::{SharedClock, VoiceFeed, VoiceLoss, wait_for_sink};

pub mod domain {
    pub mod audio_mix;
    pub mod av_clock;
    pub mod finished_video;
    pub mod microphone_choice;
    pub mod notice;
    pub mod recorded_time;
    pub mod recording_state;
    pub mod screen_memory;
    pub mod start_failure;
    pub mod system_sound_option;
    pub mod video_format;
    pub mod video_naming;
    pub mod video_rename;
}

pub mod infrastructure {
    pub mod audio_start;
    pub mod bubble_sampler;
    pub mod capture_protection;
    pub mod control_windows;
    pub mod countdown_window;
    pub mod disk_space;
    pub mod finish_captions_first;
    pub mod finish_commands;
    pub mod finish_folder;
    pub mod finish_window;
    pub mod frame_scaler;
    pub mod frame_writer;
    pub mod mic_level;
    pub mod mic_warning_window;
    pub mod microphone;
    pub mod microphone_list;
    pub mod microphone_open_error;
    pub mod microphone_probe;
    pub mod pc_sound_notes;
    pub mod qpc;
    pub mod screen_recorder;
    pub mod screen_recorder_captions;
    pub mod screen_watch;
    pub mod subtitled_commands;
    pub mod system_context;
    pub mod system_sound;
    pub mod toast_notifier;
    pub mod video_encoding;
    pub mod video_folder;
    pub mod video_move;
    pub mod voice_thread;
    pub mod window_placement;
}

pub mod capture_watch;
pub mod disk_guard;
pub mod finish;
pub mod finish_errors;
pub mod microphone_gate;
pub mod mixing_sink;
mod recording_pause;
pub mod recording_service;
mod recording_watches;
pub mod session;
pub mod shared_recording;
mod start_failure;
pub mod voice_feed;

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
    /// Aucun écran à enregistrer n'a été trouvé.
    NoScreen,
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
    /// La capture s'est-elle arrêtée seule (écran débranché, écriture refusée) ? Par défaut non :
    /// une doublure de test n'a pas de capture qui s'arrête.
    fn has_ended(&self) -> bool {
        false
    }
    /// La prochaine vidéo contiendra-t-elle la voix du micro ? Oui par défaut ; une doublure de test
    /// qui n'enregistre rien n'a pas à le savoir.
    fn use_voice(&mut self, _enabled: bool) {}
    /// La vidéo en cours porte-t-elle encore la voix ? Non si le micro n'a pas pu s'ouvrir après le
    /// compte à rebours, ou s'il a disparu depuis. Oui par défaut, pour une doublure de test.
    fn has_voice(&self) -> bool {
        true
    }
    /// Pourquoi la voix ne va pas à la vidéo, s'il y a une raison. Par défaut : le micro a disparu.
    fn voice_loss(&self) -> Option<VoiceLossKind> {
        (!self.has_voice()).then_some(VoiceLossKind::Disappeared)
    }
    /// Le nom du micro choisi quand il manquait au démarrage et que le micro par défaut a pris sa
    /// place. Par défaut : rien à dire (une doublure de test n'a pas de micro choisi).
    fn missing_microphone(&self) -> Option<String> {
        None
    }
    /// Ce que la vidéo en cours fait du son du PC. Par défaut : rien (une doublure de test n'en capte pas).
    fn system_sound(&self) -> SystemSoundState {
        SystemSoundState::Off
    }
    /// Suspend la vidéo : plus aucune image ni aucun son n'y entre, et rien n'est envoyé à l'encodeur
    /// jusqu'à `resume`. Sans effet par défaut (une doublure de test n'a rien à suspendre).
    fn pause(&mut self) {}
    /// Reprend la vidéo là où elle s'était arrêtée : la durée de la pause n'y apparaît pas.
    fn resume(&mut self) {}
}

/// Pourquoi la voix ne va pas à la vidéo : le micro a disparu en cours d'enregistrement, ou la voix
/// n'a jamais pu démarrer (encodeur qui refuse la piste, micro qui ne se rouvre pas).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceLossKind {
    Disappeared,
    Unavailable,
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
    /// Dit à la barre si la vidéo porte la voix (icône du micro barrée sinon). Sans effet par défaut.
    fn set_voice(&self, _has_voice: bool) {}
    /// Dit à la barre si la vidéo porte le son du PC (icône de haut-parleur). Sans effet par défaut.
    fn set_system_sound(&self, _is_recorded: bool) {}
    /// La barre passe en pause (`true`) ou reprend (`false`) ; `recorded` est la durée enregistrée à
    /// cet instant, d'où le chrono repart exactement. Sans effet par défaut.
    fn set_pause(&self, _is_paused: bool, _recorded: Duration) {}
    /// Affiche « 3, 2, 1 » au centre de cet écran avant une reprise, et rend la main à la fin : la
    /// vidéo est en pause pendant ce temps, rien du compte à rebours n'y entre. Sans effet par défaut.
    fn run_resume_countdown(&self, _screen: ScreenTarget) {}
    /// L'arrêt commence : ouvre la fenêtre de fin de cette vidéo (« Finalisation… ») sur cet écran,
    /// sans attendre qu'elle s'affiche. Rend le numéro à donner à `video_finalized`. Par défaut,
    /// aucune fenêtre : une doublure de test n'en a pas.
    fn show_finish(&self, _video: FinishedVideo, _screen: ScreenTarget) -> Option<u32> {
        None
    }
    /// L'encodeur a fermé le fichier (`true`) ou n'a pas pu le terminer (`false`) : la fenêtre de
    /// fin de ce numéro passe à « prête », ou se ferme.
    fn video_finalized(&self, _id: u32, _is_ready: bool) {}
}

/// L'espace libre d'un disque ; l'adaptateur Windows est `VolumeDiskSpace`, les tests utilisent
/// une doublure.
pub trait DiskSpace: Send + Sync {
    /// Octets libres sur le disque qui porte `folder` ; `None` si la mesure est impossible.
    fn free_bytes(&self, folder: &Path) -> Option<u64>;
}

/// Ce qui prévient le créateur par une notification Windows ; l'adaptateur est `ToastNotifier`,
/// les tests utilisent une doublure.
pub trait Notifier: Send + Sync {
    fn notify(&self, notice: Notice);
}

/// Un paquet de voix : stéréo entrelacée (gauche, droite, gauche…), 16 bits, 48 kHz, avec l'instant QPC (100 ns) de son premier
/// échantillon, donné par Windows à la capture.
pub struct AudioPacket {
    pub qpc_start: i64,
    pub samples: Vec<i16>,
}

/// Ce qu'un appel de lecture du micro a rapporté.
pub enum MicrophoneRead {
    Packet(AudioPacket),
    /// Un paquet dont Windows signale l'heure douteuse (`timestamp_error`) : sa date n'est pas sûre.
    DoubtfulTime(AudioPacket),
    /// Rien de nouveau pour l'instant : l'appelant peut vérifier s'il doit s'arrêter.
    Idle,
    /// Le flux est terminé (doublures de test ; un vrai micro ne se termine pas seul).
    Ended,
}

/// Ce qui empêche d'ouvrir ou de continuer à lire le micro. Le détail technique va au journal,
/// jamais au créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicrophoneError {
    /// Aucun micro branché à l'ouverture.
    NoDevice,
    /// Windows refuse l'accès au micro (paramètres de confidentialité).
    AccessDenied,
    /// Le micro n'a pas pu être ouvert, pour une autre raison.
    Open,
    /// La lecture du micro a échoué en cours de route.
    Read,
    /// L'encodeur ne reçoit plus de son.
    Write,
}

/// Le micro par défaut de Windows ; l'adaptateur est `WasapiMicrophone`, les tests utilisent une
/// doublure. Un micro vit sur le fil qui l'a ouvert (objets COM) : il n'est donc pas `Send`.
pub trait Microphone {
    /// Rend le paquet suivant, ou `Idle` si rien n'est arrivé dans un court délai.
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError>;
}

/// Où va la voix : l'encodeur MP4 (adaptateur de `screen_recorder`), ou une doublure de test.
/// Le son reçu (stéréo entrelacée) est daté par son nombre de trames : `VoiceFeed` garantit qu'il colle à
/// l'horloge commune en insérant du silence ou en écartant des échantillons.
pub trait AudioSink: Send {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError>;
}
