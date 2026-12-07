// Capture de l'écran choisi au démarrage et encodage en MP4 H.264 + AAC (`windows-capture` 2.0.1 :
// Windows.Graphics.Capture + encodeur matériel de Media Foundation).
// Le calque d'effets (anneau, ondes, touches) est une fenêtre ordinaire de l'écran : il est capturé
// avec lui, jamais redessiné. Les fenêtres de contrôle, elles, sont exclues de la capture.
// La voix du micro (`microphone.rs`) entre dans le même encodeur, sur la même horloge que l'image.

use std::error::Error;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Once, PoisonError};
use std::thread;
use std::time::Duration;

use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::VideoEncoder;
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

use super::frame_scaler::{SourceImage, scale_region_flipped};
use super::microphone::{SinkPort, VoiceThread};
use super::video_encoding::{EncoderSink, SharedEncoder, create_encoder, lock_encoder};
use crate::features::recording::domain::av_clock::{AvClock, VOICE_SAMPLE_RATE};
use crate::features::recording::domain::video_format::{FRAME_RATE, VideoFormat, VideoSize};
use crate::features::recording::{
    Recorder, RecorderError, ScreenTarget, SharedClock, VoiceLoss, VoiceLossKind,
};
use crate::features::zoom::LiveZoomState;
use crate::features::zoom::domain::live_zoom::ScreenRect;
use crate::features::zoom::domain::visible_area::{PixelRect, visible_region};

type BoxError = Box<dyn Error + Send + Sync>;

/// Écart minimal demandé à Windows entre deux images (≈ 30 par seconde).
const MIN_FRAME_INTERVAL: Duration = Duration::from_millis(1000 / FRAME_RATE as u64);

/// Le lien entre la capture et le fil de la voix : l'horloge commune, et le port où déposer
/// l'encodeur dès qu'il existe.
struct VoiceLink {
    clock: SharedClock,
    sink_port: SinkPort,
    loss: VoiceLoss,
}

/// La capture (Windows Graphics Capture) voit-elle déjà le grossissement plein écran de l'API
/// Magnification ? Non selon les sources trouvées (une capture d'écran de l'affichage ne montre pas
/// le zoom du grossisseur de Windows, forum OBS « Why doesn't OBS capture windows magnifier? » ; la doc
/// Microsoft de l'API ne dit rien d'une capture), donc Wouzz recadre lui-même chaque image. Si la
/// vidéo montre un double grossissement, passer à `true` : le recadrage est alors sauté.
/// À trancher sur une vidéo au test groupé de US-009.
const CAPTURE_SEES_MAGNIFIER: bool = false;

/// Ce que le fil de capture reçoit au démarrage.
struct CaptureJob {
    file: PathBuf,
    size: VideoSize,
    voice: Option<VoiceLink>,
    /// L'écran enregistré (pixels du bureau) et le zoom en direct dont la vidéo reprend la zone.
    screen: ScreenRect,
    zoom: LiveZoomState,
}

/// Reçoit chaque image de l'écran et la donne à l'encodeur.
struct FrameWriter {
    encoder: SharedEncoder,
    size: VideoSize,
    /// Image réduite, réutilisée d'une image à l'autre.
    scaled: Vec<u8>,
    screen: ScreenRect,
    zoom: LiveZoomState,
    /// Horloge commune avec la voix, si la vidéo en a une ; son origine est la première image.
    clock: Option<SharedClock>,
    origin_sent: bool,
}

impl FrameWriter {
    /// Clôt le fichier : l'encodeur écrit la fin du MP4, la vidéo devient lisible.
    fn finish(&mut self) -> Result<(), BoxError> {
        let encoder = lock_encoder(&self.encoder).take();
        match encoder {
            Some(encoder) => Ok(encoder.finish()?),
            None => Ok(()),
        }
    }

    /// La première image donne l'origine de l'horloge commune : c'est aussi le zéro de l'encodeur.
    fn mark_origin(&mut self, frame: &Frame) -> Result<(), BoxError> {
        if self.origin_sent {
            return Ok(());
        }
        if let Some(clock) = &self.clock {
            let qpc = frame.timestamp()?.Duration;
            clock
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .set_origin(qpc);
        }
        self.origin_sent = true;
        Ok(())
    }

    /// Zone de l'image que le zoom en direct laisse voir à cet instant (l'image entière sans zoom).
    fn zoomed_region(&self, width: u32, height: u32) -> PixelRect {
        if CAPTURE_SEES_MAGNIFIER {
            return PixelRect::full(width, height);
        }
        visible_region(self.zoom.shown_view(), self.screen, (width, height))
    }

    /// Image d'une autre taille que la vidéo, ou zoomée : recadrée puis réduite sur le processeur
    /// avant l'encodage.
    fn send_scaled(&mut self, frame: &mut Frame, region: PixelRect) -> Result<(), BoxError> {
        let timestamp = frame.timestamp()?.Duration;
        let (width, height) = (frame.width(), frame.height());
        let mut buffer = frame.buffer()?;
        let pitch = buffer.row_pitch() as usize;
        let source = SourceImage {
            pixels: buffer.as_raw_buffer(),
            width,
            height,
            pitch,
        };
        if !scale_region_flipped(&source, region, self.size, &mut self.scaled) {
            return Err("image d'écran inexploitable".into());
        }
        let mut guard = lock_encoder(&self.encoder);
        let encoder = guard.as_mut().ok_or("encodeur déjà fermé")?;
        Ok(encoder.send_frame_buffer(&self.scaled, timestamp)?)
    }
}

impl GraphicsCaptureApiHandler for FrameWriter {
    type Flags = CaptureJob;
    type Error = BoxError;

    fn new(context: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let job = context.flags;
        let (encoder, voice) = create_encoder_or_silent(&job)?;
        let encoder: SharedEncoder = Arc::new(Mutex::new(Some(encoder)));
        let clock = voice.map(|link| {
            let sink = EncoderSink {
                encoder: Arc::clone(&encoder),
            };
            // Le fil de la voix attend ce dépôt pour commencer à lire le micro.
            let _ = link.sink_port.send(Box::new(sink));
            Arc::clone(&link.clock)
        });
        Ok(Self {
            encoder,
            size: job.size,
            scaled: Vec::new(),
            screen: job.screen,
            zoom: job.zoom,
            clock,
            origin_sent: false,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        _control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        self.mark_origin(frame)?;
        let region = self.zoomed_region(frame.width(), frame.height());
        let is_whole = region == PixelRect::full(frame.width(), frame.height());
        if is_whole && frame.width() == self.size.width && frame.height() == self.size.height {
            let mut guard = lock_encoder(&self.encoder);
            let encoder = guard.as_mut().ok_or("encodeur déjà fermé")?;
            return Ok(encoder.send_frame(frame)?);
        }
        self.send_scaled(frame, region)
    }
}

/// Un enregistrement en cours : le fil de capture et son écrivain d'images.
type Capture = windows_capture::capture::CaptureControl<FrameWriter, BoxError>;

/// Enregistre l'écran choisi au démarrage dans un fichier MP4.
pub struct ScreenRecorder {
    capture: Option<Capture>,
    voice: Option<VoiceThread>,
    /// Faux après « Enregistrer sans voix » : le micro n'est alors pas ouvert.
    is_voice_enabled: bool,
    /// Le zoom en direct, dont la vidéo reprend la zone affichée.
    zoom: LiveZoomState,
}

impl ScreenRecorder {
    pub fn new(zoom: LiveZoomState) -> Self {
        Self {
            capture: None,
            voice: None,
            is_voice_enabled: true,
            zoom,
        }
    }
}

/// Ouvre le micro par défaut et prépare son lien avec la capture. Sans micro exploitable, la
/// vidéo part sans voix : le créateur en a déjà été averti avant le compte à rebours.
fn open_voice() -> Option<(VoiceThread, VoiceLink)> {
    let clock: SharedClock = Arc::new(Mutex::new(AvClock::new(VOICE_SAMPLE_RATE)));
    let thread = VoiceThread::open(Arc::clone(&clock)).ok()?;
    let sink_port = thread.sink_port()?;
    let loss = thread.loss.clone();
    let link = VoiceLink {
        clock,
        sink_port,
        loss,
    };
    Some((thread, link))
}

/// Crée l'encodeur avec la piste de voix prévue. Si l'encodeur la refuse, la vidéo part sans voix :
/// la voix est marquée perdue (la barre se barre, le fil de la voix s'arrête).
fn create_encoder_or_silent(
    job: &CaptureJob,
) -> Result<(VideoEncoder, Option<&VoiceLink>), BoxError> {
    let voice = job.voice.as_ref();
    match create_encoder(&job.file, job.size, voice.is_some()) {
        Ok(encoder) => Ok((encoder, voice)),
        // Une voix qui empêcherait la vidéo de démarrer ne vaut pas la vidéo : on la retire.
        Err(error) if voice.is_some() => {
            log_failure(&format!("piste de voix refusée, vidéo sans voix ({error})"));
            if let Some(link) = voice {
                link.loss.mark(VoiceLossKind::Unavailable);
            }
            Ok((create_encoder(&job.file, job.size, false)?, None))
        }
        Err(error) => Err(error.into()),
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
        let (voice, link) = if self.is_voice_enabled {
            open_voice().unzip()
        } else {
            (None, None)
        };
        let job = CaptureJob {
            file,
            size: VideoFormat::output_size(screen.width, screen.height),
            voice: link,
            screen: screen_rect(screen),
            zoom: self.zoom.clone(),
        };
        let settings = capture_settings(monitor, job);
        let capture = FrameWriter::start_free_threaded(settings).map_err(|error| {
            log_failure(&error.to_string());
            RecorderError::Start
        })?;
        self.capture = Some(capture);
        self.voice = voice;
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let capture = self.capture.take().ok_or(RecorderError::NotRunning)?;
        // La voix s'arrête d'abord : plus aucun son n'arrive quand on clôt l'encodeur.
        if let Some(voice) = self.voice.take() {
            voice.stop();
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

    /// Sans voix demandée, sans micro à la réouverture ou micro disparu : non.
    fn has_voice(&self) -> bool {
        self.voice.as_ref().is_some_and(|voice| !voice.is_lost())
    }

    /// Le micro a disparu, ou il ne s'est pas ouvert alors que la voix était demandée.
    fn voice_loss(&self) -> Option<VoiceLossKind> {
        match &self.voice {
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

/// Seule la raison technique va au journal ; le créateur reçoit un message en français ailleurs.
fn log_failure(reason: &str) {
    eprintln!("enregistrement de l'écran : {reason}");
}
