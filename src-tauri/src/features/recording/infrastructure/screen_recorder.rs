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

use super::audio_start::{AudioStart, open_audio};
use super::bubble_sampler::{BubbleSampler, SharedTrace};
use super::frame_writer::{CaptureJob, FrameWriter, log_failure};
use super::microphone::VoiceThread;
use super::qpc;
use super::system_sound::SystemSoundThread;
use crate::features::camera::bubble_tracking::BubbleTracking;
use crate::features::camera::domain::bubble_trace::BubbleTrace;
use crate::features::captions::CaptionService;
use crate::features::captions::infrastructure::voice_copy::VoiceCopy;
use crate::features::captions::jobs::CaptionStatus;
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
    /// L'horloge commune de la vidéo en cours : elle porte l'origine et les pauses.
    clock: Option<SharedClock>,
    /// Faux après « Enregistrer sans voix » : le micro n'est alors pas ouvert.
    is_voice_enabled: bool,
    /// Vrai quand le micro ne s'est pas ouvert alors que la voix était demandée : la voix muette le remplace.
    voice_fallback: bool,
    /// Le zoom en direct, dont la vidéo reprend la zone affichée.
    zoom: LiveZoomState,
    /// Les sous-titres : copie de la voix au démarrage, transcription à l'arrêt.
    captions: CaptionService,
    /// Ce qu'il faut transcrire à l'arrêt : la copie de la voix et la vidéo qu'elle accompagne.
    pending_captions: Option<(VoiceCopy, PathBuf)>,
    /// La bulle caméra : sa place du moment, et les traces gardées pour la version sous-titrée.
    bubble: BubbleTracking,
    /// La trace de la vidéo en cours, gardée sous le nom de son fichier à l'arrêt.
    trace: Option<(PathBuf, SharedTrace)>,
}

impl ScreenRecorder {
    pub fn new(
        zoom: LiveZoomState,
        system_sound_option: SystemSoundOption,
        captions: CaptionService,
        bubble: BubbleTracking,
    ) -> Self {
        Self {
            capture: None,
            voice: None,
            system_sound: None,
            system_sound_option,
            system_state: SystemSoundState::Off,
            clock: None,
            is_voice_enabled: true,
            voice_fallback: false,
            zoom,
            captions,
            pending_captions: None,
            bubble,
            trace: None,
        }
    }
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
        let clock: SharedClock = Arc::new(Mutex::new(AvClock::new(VOICE_SAMPLE_RATE)));
        let sound = self.system_sound_option.is_enabled();
        let mut audio = open_audio(&clock, self.is_voice_enabled, sound);
        let copy = self.attach_voice_copy(&mut audio);
        // Sous-titres cochés sans aucune piste de voix : rien à copier, donc rien à transcrire.
        let is_silent = audio.link.is_none() && self.captions.is_enabled();
        let video = file.clone();
        let trace: SharedTrace = Arc::new(Mutex::new(BubbleTrace::default()));
        let size = VideoFormat::output_size(screen.width, screen.height);
        let job = CaptureJob {
            file,
            size,
            voice: audio.link,
            clock: Arc::clone(&clock),
            screen: screen_rect(screen),
            zoom: self.zoom.clone(),
            bubble: BubbleSampler::new(
                self.bubble.spot.clone(),
                screen_rect(screen),
                size,
                Arc::clone(&trace),
            ),
        };
        let settings = capture_settings(monitor, job);
        let capture = FrameWriter::start_free_threaded(settings).map_err(|error| {
            log_failure(&error.to_string());
            if let Some(copy) = &copy {
                copy.delete();
            }
            RecorderError::Start
        })?;
        self.capture = Some(capture);
        if is_silent {
            self.captions.jobs().settle(&video, CaptionStatus::NoSpeech);
        }
        self.trace = Some((video.clone(), trace));
        self.pending_captions = copy.map(|copy| (copy, video));
        self.clock = Some(clock);
        self.voice = audio.voice;
        self.system_sound = audio.system;
        self.system_state = audio.system_state;
        self.voice_fallback = audio.voice_fallback;
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let capture = self.capture.take().ok_or(RecorderError::NotRunning)?;
        self.clock = None;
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
            self.trace = None;
            self.drop_captions();
            return Err(RecorderError::Finish);
        }
        self.keep_bubble_trace();
        self.start_captions();
        Ok(())
    }

    fn has_ended(&self) -> bool {
        self.capture.as_ref().is_some_and(Capture::is_finished)
    }

    /// L'horloge commune écarte dès cet instant les images et les paquets de son : l'encodeur ne
    /// reçoit plus rien, sur aucune piste, jusqu'à la reprise.
    fn pause(&mut self) {
        if let Some(clock) = &self.clock {
            lock_clock(clock).pause(qpc::now_ticks());
        }
    }

    fn resume(&mut self) {
        if let Some(clock) = &self.clock {
            lock_clock(clock).resume(qpc::now_ticks());
        }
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

impl ScreenRecorder {
    /// Case « Sous-titres » cochée : la voix est aussi copiée, avant le mélange avec le son du PC.
    /// Sans piste de voix (« Enregistrer sans voix »), rien à copier.
    fn attach_voice_copy(&self, audio: &mut AudioStart) -> Option<VoiceCopy> {
        let link = audio.link.as_mut()?;
        let (copy, writer) = self.captions.begin_copy()?;
        link.copy = Some(writer);
        Some(copy)
    }

    /// La vidéo est finalisée : sa trace de la bulle est gardée pour la version sous-titrée.
    fn keep_bubble_trace(&mut self) {
        if let Some((video, trace)) = self.trace.take() {
            let noted = trace
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            self.bubble.traces.keep(video, noted.clone());
        }
    }

    /// La vidéo est finalisée : la transcription part sur un fil à part, sans la retarder.
    fn start_captions(&mut self) {
        if let Some((copy, video)) = self.pending_captions.take() {
            self.captions.transcribe_in_background(copy, video);
        }
    }

    /// La vidéo n'a pas pu être finalisée : pas de sous-titres, et la copie de la voix s'efface.
    fn drop_captions(&mut self) {
        if let Some((copy, _)) = self.pending_captions.take() {
            copy.delete();
        }
    }
}

fn lock_clock(clock: &SharedClock) -> std::sync::MutexGuard<'_, AvClock> {
    clock
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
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
