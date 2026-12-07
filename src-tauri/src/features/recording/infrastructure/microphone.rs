// Le micro choisi (sinon le micro par défaut de Windows), lu par WASAPI (`wasapi` 0.28) en mode partagé, événementiel.
// Windows convertit lui-même vers 48 kHz, stéréo, 16 bits (`autoconvert`) : c'est le format de la
// piste AAC de la vidéo. Un micro mono est dupliqué sur les deux canaux par Windows ; un micro
// stéréo garde ses deux canaux. Chaque paquet garde l'instant QPC de sa capture, donné par WASAPI, que
// l'horloge commune (`AvClock`) utilise pour le placer au bon endroit.
// Les objets COM de WASAPI restent sur le fil qui les crée : `VoiceThread` ouvre et lit le micro.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use wasapi::{
    AudioCaptureClient, AudioClient, Device, DeviceEnumerator, Direction, Handle, Role, SampleType,
    StreamMode, WasapiError, WaveFormat, initialize_mta,
};

use super::microphone_open_error::classify_open_error;
use crate::features::recording::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use crate::features::recording::{
    AudioPacket, AudioSink, Microphone, MicrophoneChoice, MicrophoneError, MicrophoneRead,
    SharedClock, VoiceFeed, VoiceLoss, wait_for_sink,
};

/// Attente maximale d'un paquet avant de rendre la main pour vérifier l'arrêt.
const READ_TIMEOUT_MS: u32 = 100;
/// Combien de temps attendre l'ouverture du micro avant d'enregistrer sans voix.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
/// Octets d'un échantillon 16 bits.
const BYTES_PER_SAMPLE: usize = 2;
/// Octets d'une trame stéréo 16 bits (un échantillon par canal).
const BYTES_PER_FRAME: usize = BYTES_PER_SAMPLE * VOICE_CHANNELS;

/// Le micro ouvert, prêt à lire ; le flux ne démarre qu'à la première lecture.
pub struct WasapiMicrophone {
    client: AudioClient,
    capture: AudioCaptureClient,
    event: Handle,
    started: bool,
    /// Le nom du micro, pour l'accueil seulement : jamais écrit ni journalisé.
    device_name: String,
    /// Vrai quand le micro choisi ne s'est pas ouvert et que le micro par défaut l'a remplacé.
    is_replacement: bool,
}

impl WasapiMicrophone {
    /// Ouvre le micro par défaut : rôle « communications » d'abord (un micro-casque en fait
    /// souvent son périphérique de communication), puis rôle « console ».
    pub fn open() -> Result<Self, MicrophoneError> {
        Self::open_choice(&MicrophoneChoice::Default)
    }

    /// Ouvre le micro choisi par le créateur ; s'il ne s'ouvre pas (débranché, identifiant changé),
    /// le micro par défaut de Windows prend le relais pour que la vidéo ait sa voix.
    pub fn open_choice(choice: &MicrophoneChoice) -> Result<Self, MicrophoneError> {
        Self::try_open(choice).map_err(|error| {
            let kind = classify_open_error(&error);
            log_failure(&format!(
                "ouverture du micro impossible ({kind:?}, {error})"
            ));
            kind
        })
    }

    fn try_open(choice: &MicrophoneChoice) -> Result<Self, WasapiError> {
        let enumerator = DeviceEnumerator::new()?;
        if let Some(id) = choice.id() {
            let opened = enumerator
                .get_device(id)
                .and_then(|device| Self::open_on(&device));
            match opened {
                Ok(microphone) => return Ok(microphone),
                Err(_) => log_failure("micro choisi introuvable, micro par défaut utilisé"),
            }
        }
        let device = enumerator
            .get_default_device_for_role(Direction::Capture, Role::Communications)
            .or_else(|_| {
                enumerator.get_default_device_for_role(Direction::Capture, Role::Console)
            })?;
        let mut microphone = Self::open_on(&device)?;
        microphone.is_replacement = choice.id().is_some();
        Ok(microphone)
    }

    /// Ouvre ce périphérique en capture 48 kHz stéréo 16 bits. Sur une sortie son (périphérique de
    /// rendu), WASAPI en fait une capture « loopback » : c'est ce que le son du PC utilise.
    pub(super) fn open_on(device: &Device) -> Result<Self, WasapiError> {
        let device_name = device.get_friendlyname().unwrap_or_default();
        let mut client = device.get_iaudioclient()?;
        let format = WaveFormat::new(
            16,
            16,
            SampleType::Int,
            VOICE_SAMPLE_RATE as usize,
            VOICE_CHANNELS,
            None,
        );
        let (period, _) = client.get_device_period()?;
        let mode = StreamMode::EventsShared {
            autoconvert: true,
            buffer_duration_hns: period,
        };
        client.initialize_client(&format, Direction::Capture, mode, None)?;
        let event = client.set_get_eventhandle()?;
        let capture = client.get_audiocaptureclient()?;
        Ok(Self {
            client,
            capture,
            event,
            started: false,
            device_name,
            is_replacement: false,
        })
    }

    pub fn device_name(&self) -> &str {
        &self.device_name
    }

    /// Le micro choisi manquait : celui-ci est le micro par défaut de Windows, pris à sa place.
    pub fn is_replacement(&self) -> bool {
        self.is_replacement
    }

    /// Lit le paquet prêt, s'il y en a un. Un `timestamp_error` de Windows rend son heure douteuse.
    fn read_ready_packet(&self) -> Result<Option<MicrophoneRead>, WasapiError> {
        let frames = self.capture.get_next_packet_size()?.unwrap_or(0) as usize;
        if frames == 0 {
            return Ok(None);
        }
        let mut bytes = vec![0u8; frames * BYTES_PER_FRAME];
        let (read, info) = self.capture.read_from_device(&mut bytes)?;
        let samples = bytes[..read as usize * BYTES_PER_FRAME]
            .as_chunks::<BYTES_PER_SAMPLE>()
            .0
            .iter()
            .map(|&pair| i16::from_le_bytes(pair))
            .collect();
        let packet = AudioPacket {
            qpc_start: info.timestamp as i64,
            samples,
        };
        Ok(Some(if info.flags.timestamp_error {
            MicrophoneRead::DoubtfulTime(packet)
        } else {
            MicrophoneRead::Packet(packet)
        }))
    }

    fn read_or_wait(&mut self) -> Result<MicrophoneRead, WasapiError> {
        if !self.started {
            self.client.start_stream()?;
            self.started = true;
        }
        // Un paquet déjà prêt se lit sans attendre : l'événement ne signale que les nouveaux.
        if let Some(read) = self.read_ready_packet()? {
            return Ok(read);
        }
        match self.event.wait_for_event(READ_TIMEOUT_MS) {
            Ok(()) => Ok(self.read_ready_packet()?.unwrap_or(MicrophoneRead::Idle)),
            Err(WasapiError::EventTimeout) => Ok(MicrophoneRead::Idle),
            Err(error) => Err(error),
        }
    }
}

impl Microphone for WasapiMicrophone {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        self.read_or_wait().map_err(|error| {
            log_failure(&format!("lecture du micro interrompue ({error})"));
            MicrophoneError::Read
        })
    }
}

impl Drop for WasapiMicrophone {
    fn drop(&mut self) {
        if self.started {
            let _ = self.client.stop_stream();
        }
    }
}

/// Port par lequel l'enregistreur donne l'encodeur au fil de la voix, une fois créé.
pub type SinkPort = Sender<Box<dyn AudioSink>>;

/// Le fil de la voix : ouvre le micro, attend l'encodeur, puis lit jusqu'à l'arrêt.
pub struct VoiceThread {
    stop: Arc<AtomicBool>,
    /// « La voix ne va plus à la vidéo » ; la capture le lève si l'encodeur refuse la piste.
    pub loss: VoiceLoss,
    sink_port: Option<SinkPort>,
    handle: Option<JoinHandle<()>>,
    /// Le micro choisi manquait à l'ouverture : la voix vient du micro par défaut.
    is_chosen_missing: bool,
}

impl VoiceThread {
    /// Ouvre le micro sur un nouveau fil ; `Err` si aucun micro n'est exploitable (la vidéo
    /// partira alors sans voix). Le son ne commence qu'à l'arrivée de l'encodeur.
    pub fn open(clock: SharedClock, choice: MicrophoneChoice) -> Result<Self, MicrophoneError> {
        Self::open_source(clock, VoiceSource::Microphone(choice))
    }

    /// Voix muette (« Enregistrer sans voix » avec le son du PC) : rien à ouvrir, l'horloge la fait avancer.
    pub fn open_silent(clock: SharedClock) -> Result<Self, MicrophoneError> {
        Self::open_source(clock, VoiceSource::Silent)
    }

    fn open_source(clock: SharedClock, source: VoiceSource) -> Result<Self, MicrophoneError> {
        let stop = Arc::new(AtomicBool::new(false));
        let (opened_tx, opened_rx) = mpsc::sync_channel(1);
        let (sink_port, sink_rx) = mpsc::channel();
        let loss = VoiceLoss::default();
        let job = VoiceJob {
            source,
            clock,
            loss: loss.clone(),
            stop: Arc::clone(&stop),
        };
        let handle = thread::spawn(move || voice_main(job, &opened_tx, &sink_rx));
        let mut thread = Self {
            stop,
            loss,
            sink_port: Some(sink_port),
            handle: Some(handle),
            is_chosen_missing: false,
        };
        match opened_rx.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(is_chosen_missing)) => {
                thread.is_chosen_missing = is_chosen_missing;
                Ok(thread)
            }
            Ok(Err(error)) => Err(error),
            Err(_) => {
                // Le fil reste bloqué à l'ouverture : on le détache sans l'attendre. Il s'arrêtera
                // seul (arrêt demandé, port fermé) et n'écrira jamais dans un encodeur.
                thread.stop.store(true, Ordering::Release);
                thread.handle = None;
                Err(MicrophoneError::Open)
            }
        }
    }

    /// Le micro choisi n'a pas pu s'ouvrir : le micro par défaut de Windows enregistre à sa place.
    pub fn is_chosen_missing(&self) -> bool {
        self.is_chosen_missing
    }

    /// Le port à donner à la capture : elle y dépose l'encodeur dès qu'il existe.
    pub fn sink_port(&self) -> Option<SinkPort> {
        self.sink_port.clone()
    }

    /// Le micro a-t-il disparu en cours de route ? La voix est alors remplacée par du silence.
    pub fn is_lost(&self) -> bool {
        self.loss.is_lost()
    }

    /// Arrête la lecture et attend la fin du fil (le micro est alors fermé).
    pub fn stop(self) {
        drop(self);
    }
}

impl Drop for VoiceThread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        // Fermer le port réveille un fil qui attendrait encore l'encodeur.
        self.sink_port = None;
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Ce que le fil de la voix partage avec l'enregistreur.
struct VoiceJob {
    source: VoiceSource,
    clock: SharedClock,
    loss: VoiceLoss,
    stop: Arc<AtomicBool>,
}

/// D'où vient le son de la piste « voix ».
#[derive(Clone)]
enum VoiceSource {
    Microphone(MicrophoneChoice),
    Silent,
}

/// Le micro ouvert (ou la voix muette), et si le micro par défaut a remplacé le micro choisi.
struct OpenedSource {
    microphone: Option<Box<dyn Microphone>>,
    is_chosen_missing: bool,
}

fn open_source(job: &VoiceJob) -> Result<OpenedSource, MicrophoneError> {
    match &job.source {
        VoiceSource::Microphone(choice) => {
            let microphone = WasapiMicrophone::open_choice(choice)?;
            Ok(OpenedSource {
                is_chosen_missing: microphone.is_replacement(),
                microphone: Some(Box::new(microphone)),
            })
        }
        VoiceSource::Silent => Ok(OpenedSource {
            microphone: None,
            is_chosen_missing: false,
        }),
    }
}

fn voice_main(
    job: VoiceJob,
    opened: &mpsc::SyncSender<Result<bool, MicrophoneError>>,
    sinks: &Receiver<Box<dyn AudioSink>>,
) {
    if initialize_mta().is_err() {
        let _ = opened.send(Err(MicrophoneError::Open));
        return;
    }
    let OpenedSource {
        mut microphone,
        is_chosen_missing,
    } = match open_source(&job) {
        Ok(source) => source,
        Err(error) => {
            let _ = opened.send(Err(error));
            return;
        }
    };
    let _ = opened.send(Ok(is_chosen_missing));
    // Sans encodeur (démarrage échoué, voix refusée, arrêt), le fil s'arrête ici.
    let Some(sink) = wait_for_sink(sinks, &job.stop, &job.loss) else {
        return;
    };
    let mut feed = VoiceFeed::new(job.clock, sink).with_loss(job.loss);
    let result = match microphone.as_deref_mut() {
        Some(microphone) => feed.run(microphone, &job.stop),
        None => feed.run_silent(&job.stop),
    };
    if let Err(error) = result {
        log_failure(&format!("la voix s'arrête ({error:?})"));
    }
}

/// Seule la raison technique va au journal, sans nom de périphérique.
fn log_failure(reason: &str) {
    eprintln!("micro : {reason}");
}
