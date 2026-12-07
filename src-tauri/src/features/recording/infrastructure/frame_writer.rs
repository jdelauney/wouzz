// Écrivain d'images de la capture : reçoit chaque image de l'écran (Windows Graphics Capture),
// recadre celle que le zoom en direct laisse voir, puis la donne à l'encodeur MP4.

use std::error::Error;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::VideoEncoder;
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;

use super::frame_scaler::{SourceImage, scale_region_flipped};
use super::microphone::SinkPort;
use super::video_encoding::{EncoderSink, SharedEncoder, create_encoder, lock_encoder};
use crate::features::recording::domain::audio_mix::SharedTrack;
use crate::features::recording::domain::video_format::VideoSize;
use crate::features::recording::{AudioSink, MixingSink, SharedClock, VoiceLoss, VoiceLossKind};
use crate::features::zoom::LiveZoomState;
use crate::features::zoom::domain::live_zoom::ScreenRect;
use crate::features::zoom::domain::visible_area::{PixelRect, visible_region};

type BoxError = Box<dyn Error + Send + Sync>;

/// Le lien entre la capture et le fil de la voix : l'horloge commune, et le port où déposer
/// l'encodeur dès qu'il existe.
pub(super) struct VoiceLink {
    pub(super) clock: SharedClock,
    pub(super) sink_port: SinkPort,
    pub(super) loss: VoiceLoss,
    /// Le son du PC, à mélanger à la voix ; `None` si la case est décochée ou la sortie son absente.
    pub(super) system: Option<SharedTrack>,
}

/// La capture (Windows Graphics Capture) voit-elle déjà le grossissement plein écran de l'API
/// Magnification ? Non selon les sources trouvées (une capture d'écran de l'affichage ne montre pas
/// le zoom du grossisseur de Windows, forum OBS « Why doesn't OBS capture windows magnifier? » ; la doc
/// Microsoft de l'API ne dit rien d'une capture), donc Wouzz recadre lui-même chaque image. Si la
/// vidéo montre un double grossissement, passer à `true` : le recadrage est alors sauté.
/// À trancher sur une vidéo au test groupé de US-009.
const CAPTURE_SEES_MAGNIFIER: bool = false;

/// Ce que le fil de capture reçoit au démarrage.
pub(super) struct CaptureJob {
    pub(super) file: PathBuf,
    pub(super) size: VideoSize,
    pub(super) voice: Option<VoiceLink>,
    /// L'écran enregistré (pixels du bureau) et le zoom en direct dont la vidéo reprend la zone.
    pub(super) screen: ScreenRect,
    pub(super) zoom: LiveZoomState,
}

/// Reçoit chaque image de l'écran et la donne à l'encodeur.
pub(super) struct FrameWriter {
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
    pub(super) fn finish(&mut self) -> Result<(), BoxError> {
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
            let sink: Box<dyn AudioSink> = Box::new(EncoderSink {
                encoder: Arc::clone(&encoder),
            });
            // Avec le son du PC, la voix passe d'abord par le mélange.
            let sink = match &link.system {
                Some(track) => Box::new(MixingSink::new(sink, Arc::clone(track))),
                None => sink,
            };
            // Le fil de la voix attend ce dépôt pour commencer à lire le micro.
            let _ = link.sink_port.send(sink);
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

/// Seule la raison technique va au journal ; le créateur reçoit un message en français ailleurs.
pub(super) fn log_failure(reason: &str) {
    eprintln!("enregistrement de l'écran : {reason}");
}
