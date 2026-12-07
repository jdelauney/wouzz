// Capture de l'écran choisi au démarrage et encodage en MP4 H.264 + AAC (`windows-capture` 2.0.1 :
// Windows.Graphics.Capture + encodeur matériel de Media Foundation).
// Le calque d'effets (anneau, ondes, touches) est une fenêtre ordinaire de l'écran : il est capturé
// avec lui, jamais redessiné. Les fenêtres de contrôle, elles, sont exclues de la capture.
// La voix du micro (`microphone.rs`) entre dans le même encodeur, sur la même horloge que l'image.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Once};
use std::thread;
use std::time::Duration;

use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows_capture::capture::GraphicsCaptureApiHandler;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

use super::frame_writer::{CaptureJob, FrameWriter, VoiceLink, log_failure};
use super::microphone::VoiceThread;
use super::system_sound::SystemSoundThread;
use crate::features::recording::domain::av_clock::{AvClock, VOICE_SAMPLE_RATE};
use crate::features::recording::domain::video_format::{FRAME_RATE, VideoFormat};
use crate::features::recording::{
    Recorder, RecorderError, ScreenTarget, SharedClock, SystemSoundOption, SystemSoundState,
    VoiceLossKind,
};
use crate::features::zoom::LiveZoomState;
use crate::features::zoom::domain::live_zoom::ScreenRect;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// Écart minimal demandé à Windows entre deux images (≈ 30 par seconde).
const MIN_FRAME_INTERVAL: Duration = Duration::from_millis(1000 / FRAME_RATE as u64);

/// Un enregistrement en cours : le fil de capture et son écrivain d'images.
type Capture = windows_capture::capture::CaptureControl<FrameWriter, BoxError>;

/// Enregistre l'écran choisi au démarrage dans un fichier MP4.
pub struct ScreenRecorder {
    capture: Option<Capture>,
    voice: Option<VoiceThread>,
    /// Le son du PC de la vidéo en cours, s'il est capté.
    system_sound: Option<SystemSoundThread>,
    /// La case « Son du PC » du menu, lue au démarrage de chaque enregistrement.
    system_sound_option: SystemSoundOption,
    /// Ce que la vidéo en cours fait du son du PC (fixé au démarrage).
    system_state: SystemSoundState,
    /// Faux après « Enregistrer sans voix » : le micro n'est alors pas ouvert.
    is_voice_enabled: bool,
    /// Vrai quand le micro ne s'est pas ouvert alors que la voix était demandée : la voix muette le remplace.
    voice_fallback: bool,
    /// Le zoom en direct, dont la vidéo reprend la zone affichée.
    zoom: LiveZoomState,
}

impl ScreenRecorder {
    pub fn new(zoom: LiveZoomState, system_sound_option: SystemSoundOption) -> Self {
        Self {
            capture: None,
            voice: None,
            system_sound: None,
            system_sound_option,
            system_state: SystemSoundState::Off,
            is_voice_enabled: true,
            voice_fallback: false,
            zoom,
        }
    }
}

/// Le son de la vidéo qui démarre : la voix, le son du PC, et leur lien avec la capture.
struct AudioStart {
    voice: Option<VoiceThread>,
    system: Option<SystemSoundThread>,
    link: Option<VoiceLink>,
    system_state: SystemSoundState,
    /// Le micro ne s'est pas ouvert alors que la voix était demandée : la voix muette le remplace.
    voice_fallback: bool,
}

impl AudioStart {
    /// Vidéo sans aucun son.
    fn none(system_state: SystemSoundState) -> Self {
        Self {
            voice: None,
            system: None,
            link: None,
            system_state,
            voice_fallback: false,
        }
    }
}

/// Ouvre la sortie son si la case est cochée, puis la voix : le micro par défaut, ou une voix muette
/// quand le créateur enregistre sans voix ou que le micro ne s'ouvre pas, pour garder le son du PC.
/// Sans micro ni son du PC, la vidéo part sans voix (le créateur en a été averti avant le compte à
/// rebours). Sans sortie son, la voix part seule et l'état « indisponible » déclenche la notification.
fn open_audio(is_voice_enabled: bool, with_system_sound: bool) -> AudioStart {
    let clock: SharedClock = Arc::new(Mutex::new(AvClock::new(VOICE_SAMPLE_RATE)));
    let system = with_system_sound
        .then(|| SystemSoundThread::open(Arc::clone(&clock)).ok())
        .flatten();
    let microphone = is_voice_enabled
        .then(|| VoiceThread::open(Arc::clone(&clock)).ok())
        .flatten();
    let voice_fallback = is_voice_enabled && microphone.is_none();
    let voice = microphone.or_else(|| {
        system
            .is_some()
            .then(|| VoiceThread::open_silent(Arc::clone(&clock)).ok())
            .flatten()
    });
    let system_state = SystemSoundState::of(with_system_sound, system.is_some(), voice.is_some());
    let Some(voice) = voice else {
        return AudioStart::none(system_state);
    };
    let Some(link) = voice_link(clock, &voice, system.as_ref()) else {
        return AudioStart::none(SystemSoundState::Off);
    };
    AudioStart {
        voice: Some(voice),
        system,
        link: Some(link),
        system_state,
        voice_fallback,
    }
}

/// Le lien que la capture reçoit : l'horloge, le port de l'encodeur, la perte de voix et le son du PC.
fn voice_link(
    clock: SharedClock,
    voice: &VoiceThread,
    system: Option<&SystemSoundThread>,
) -> Option<VoiceLink> {
    Some(VoiceLink {
        clock,
        sink_port: voice.sink_port()?,
        loss: voice.loss.clone(),
        system: system.map(SystemSoundThread::track),
    })
}

/// L'écran enregistré, en pixels du bureau (même repère que le zoom en direct).
fn screen_rect(screen: ScreenTarget) -> ScreenRect {
    ScreenRect {
        left: screen.left,
        top: screen.top,
        right: screen.left.saturating_add_unsigned(screen.width),
        bottom: screen.top.saturating_add_unsigned(screen.height),
    }
}

/// Réglages de la capture : curseur visible, sans liseré, au plus une image par 1/30 de seconde.
fn capture_settings(monitor: Monitor, job: CaptureJob) -> Settings<CaptureJob, Monitor> {
    Settings::new(
        monitor,
        CursorCaptureSettings::WithCursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Custom(MIN_FRAME_INTERVAL),
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        job,
    )
}

impl Recorder for ScreenRecorder {
    fn start(&mut self, file: PathBuf, screen: ScreenTarget) -> Result<(), RecorderError> {
        if self.capture.is_some() {
            return Err(RecorderError::AlreadyRunning);
        }
        keep_com_alive();
        let monitor = Monitor::from_raw_hmonitor(screen.handle as *mut c_void);
        let audio = open_audio(self.is_voice_enabled, self.system_sound_option.is_enabled());
        let job = CaptureJob {
            file,
            size: VideoFormat::output_size(screen.width, screen.height),
            voice: audio.link,
            screen: screen_rect(screen),
            zoom: self.zoom.clone(),
        };
        let settings = capture_settings(monitor, job);
        let capture = FrameWriter::start_free_threaded(settings).map_err(|error| {
            log_failure(&error.to_string());
            RecorderError::Start
        })?;
        self.capture = Some(capture);
        self.voice = audio.voice;
        self.system_sound = audio.system;
        self.system_state = audio.system_state;
        self.voice_fallback = audio.voice_fallback;
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let capture = self.capture.take().ok_or(RecorderError::NotRunning)?;
        // La voix s'arrête d'abord : plus aucun son n'arrive quand on clôt l'encodeur.
        if let Some(voice) = self.voice.take() {
            voice.stop();
        }
        if let Some(system) = self.system_sound.take() {
            system.stop();
        }
        let writer = capture.callback();
        let ended_alone = capture.is_finished();
        let stopped = capture.stop();
        // Même si l'arrêt de la capture a signalé une erreur, on clôt le fichier : ce qui est déjà
        // encodé reste lisible.
        let finished = writer.lock().finish();
        if let Err(error) = &stopped {
            log_failure(&error.to_string());
        }
        if let Err(error) = &finished {
            log_failure(&error.to_string());
        }
        // Une capture arrêtée seule rend sa propre erreur à l'arrêt : c'est la cause de l'arrêt, pas
        // un échec de la clôture ; seul le fichier clos compte alors.
        let stop_failed = stopped.is_err() && !ended_alone;
        if stop_failed || finished.is_err() {
            return Err(RecorderError::Finish);
        }
        Ok(())
    }

    fn has_ended(&self) -> bool {
        self.capture.as_ref().is_some_and(Capture::is_finished)
    }

    fn use_voice(&mut self, enabled: bool) {
        self.is_voice_enabled = enabled;
    }

    /// Sans voix demandée, sans micro à la réouverture, micro disparu ou voix muette de secours : non.
    fn has_voice(&self) -> bool {
        self.voice.as_ref().is_some_and(|voice| !voice.is_lost()) && !self.voice_fallback
    }

    /// Le son du PC n'est dans la vidéo que si l'encodeur a accepté la piste : refusée, la voix est
    /// marquée « indisponible » à l'ouverture de l'encodeur, et le son du PC part avec elle.
    fn system_sound(&self) -> SystemSoundState {
        let encoder_refused = self.voice.as_ref().and_then(|voice| voice.loss.kind())
            == Some(VoiceLossKind::Unavailable);
        match self.system_state {
            SystemSoundState::Recorded if encoder_refused => SystemSoundState::Off,
            state => state,
        }
    }

    /// Le micro a disparu, ou il ne s'est pas ouvert alors que la voix était demandée.
    fn voice_loss(&self) -> Option<VoiceLossKind> {
        match &self.voice {
            // Micro jamais ouvert : la voix muette tient la place, le son du PC reste dans la vidéo.
            Some(_) if self.voice_fallback => Some(VoiceLossKind::Unavailable),
            Some(voice) => voice.loss.kind(),
            None if self.is_voice_enabled => Some(VoiceLossKind::Unavailable),
            None => None,
        }
    }
}

/// L'encodeur de Media Foundation travaille sur des fils que la bibliothèque crée sans les
/// initialiser : tant qu'un fil COM « multi-fil » vit, ils s'y rattachent. Ce fil dort jusqu'à
/// la fin de Wouzz, pour que l'arrêt (sur un autre fil) trouve toujours ce contexte en place.
fn keep_com_alive() {
    static KEEPER: Once = Once::new();
    KEEPER.call_once(|| {
        thread::spawn(|| {
            // SAFETY : appel COM sans pointeur ; jamais relâché, le fil dure autant que Wouzz.
            let started = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if started.is_ok() {
                loop {
                    thread::park();
                }
            }
        });
    });
}
