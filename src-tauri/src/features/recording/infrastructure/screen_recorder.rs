// Capture de l'écran où se trouve le curseur et encodage en MP4 H.264 (`windows-capture` 2.0.1 :
// Windows.Graphics.Capture + encodeur matériel de Media Foundation).
// Le calque d'effets (anneau, ondes, touches) est une fenêtre ordinaire de l'écran : il est capturé
// avec lui, jamais redessiné. Les fenêtres de contrôle, elles, sont exclues de la capture.

use std::error::Error;
use std::path::PathBuf;
use std::sync::Once;
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::{
    AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoSettingsBuilder,
    VideoSettingsSubType,
};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

use super::frame_scaler::{SourceImage, scale_flipped};
use crate::features::overlay::infrastructure::screen::cursor_position;
use crate::features::recording::domain::video_format::{
    BITRATE, FRAME_RATE, VideoFormat, VideoSize,
};
use crate::features::recording::{Recorder, RecorderError};

type BoxError = Box<dyn Error + Send + Sync>;

/// Écart minimal demandé à Windows entre deux images (≈ 30 par seconde).
const MIN_FRAME_INTERVAL: Duration = Duration::from_millis(1000 / FRAME_RATE as u64);

/// Ce que le fil de capture reçoit au démarrage.
struct CaptureJob {
    file: PathBuf,
    size: VideoSize,
}

/// Reçoit chaque image de l'écran et la donne à l'encodeur.
struct FrameWriter {
    encoder: Option<VideoEncoder>,
    size: VideoSize,
    /// Image réduite, réutilisée d'une image à l'autre.
    scaled: Vec<u8>,
}

impl FrameWriter {
    /// Clôt le fichier : l'encodeur écrit la fin du MP4, la vidéo devient lisible.
    fn finish(&mut self) -> Result<(), BoxError> {
        match self.encoder.take() {
            Some(encoder) => Ok(encoder.finish()?),
            None => Ok(()),
        }
    }

    /// Image d'une autre taille que la vidéo : réduite sur le processeur avant l'encodage.
    fn send_scaled(&mut self, frame: &mut Frame) -> Result<(), BoxError> {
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
        if !scale_flipped(&source, self.size, &mut self.scaled) {
            return Err("image d'écran inexploitable".into());
        }
        let encoder = self.encoder.as_mut().ok_or("encodeur déjà fermé")?;
        Ok(encoder.send_frame_buffer(&self.scaled, timestamp)?)
    }
}

impl GraphicsCaptureApiHandler for FrameWriter {
    type Flags = CaptureJob;
    type Error = BoxError;

    fn new(context: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let job = context.flags;
        let video = VideoSettingsBuilder::new(job.size.width, job.size.height)
            .sub_type(VideoSettingsSubType::H264)
            .bitrate(BITRATE)
            .frame_rate(FRAME_RATE);
        // Pas de son dans cette version (micro : US-005).
        let audio = AudioSettingsBuilder::default().disabled(true);
        let encoder =
            VideoEncoder::new(video, audio, ContainerSettingsBuilder::default(), &job.file)?;
        Ok(Self {
            encoder: Some(encoder),
            size: job.size,
            scaled: Vec::new(),
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        _control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        if frame.width() == self.size.width && frame.height() == self.size.height {
            let encoder = self.encoder.as_mut().ok_or("encodeur déjà fermé")?;
            return Ok(encoder.send_frame(frame)?);
        }
        self.send_scaled(frame)
    }
}

/// Un enregistrement en cours : le fil de capture et son écrivain d'images.
type Capture = windows_capture::capture::CaptureControl<FrameWriter, BoxError>;

/// Enregistre l'écran du curseur dans un fichier MP4.
#[derive(Default)]
pub struct ScreenRecorder {
    capture: Option<Capture>,
}

impl ScreenRecorder {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Recorder for ScreenRecorder {
    fn start(&mut self, file: PathBuf) -> Result<(), RecorderError> {
        if self.capture.is_some() {
            return Err(RecorderError::AlreadyRunning);
        }
        keep_com_alive();
        let (monitor, screen) = monitor_under_cursor().ok_or_else(|| {
            log_failure("écran du curseur introuvable");
            RecorderError::Start
        })?;
        let job = CaptureJob {
            file,
            size: VideoFormat::output_size(screen.width, screen.height),
        };
        let settings = Settings::new(
            monitor,
            CursorCaptureSettings::WithCursor,
            DrawBorderSettings::WithoutBorder,
            SecondaryWindowSettings::Default,
            MinimumUpdateIntervalSettings::Custom(MIN_FRAME_INTERVAL),
            DirtyRegionSettings::Default,
            ColorFormat::Bgra8,
            job,
        );
        let capture = FrameWriter::start_free_threaded(settings).map_err(|error| {
            log_failure(&error.to_string());
            RecorderError::Start
        })?;
        self.capture = Some(capture);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        let capture = self.capture.take().ok_or(RecorderError::NotRunning)?;
        let writer = capture.callback();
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
        if stopped.is_err() || finished.is_err() {
            return Err(RecorderError::Finish);
        }
        Ok(())
    }
}

/// Taille physique de l'écran enregistré.
struct ScreenSize {
    width: u32,
    height: u32,
}

/// L'écran qui porte le curseur à cet instant, avec sa taille en pixels physiques.
fn monitor_under_cursor() -> Option<(Monitor, ScreenSize)> {
    let point: POINT = cursor_position()?;
    // SAFETY : appel Win32 sans pointeur à garder.
    let handle = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` vit jusqu'au retour de l'appel, `cbSize` est renseigné.
    if !unsafe { GetMonitorInfoW(handle, &mut info) }.as_bool() {
        return None;
    }
    let bounds = info.rcMonitor;
    let screen = ScreenSize {
        width: u32::try_from(bounds.right - bounds.left).ok()?,
        height: u32::try_from(bounds.bottom - bounds.top).ok()?,
    };
    Some((Monitor::from_raw_hmonitor(handle.0), screen))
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
