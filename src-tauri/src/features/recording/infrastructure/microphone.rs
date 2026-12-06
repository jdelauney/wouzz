// Le micro par défaut de Windows, lu par WASAPI (`wasapi` 0.28) en mode partagé, événementiel.
// Windows convertit lui-même vers 48 kHz, mono, 16 bits (`autoconvert`) : c'est le format de la
// piste AAC de la vidéo. Chaque paquet garde l'instant QPC de sa capture, donné par WASAPI, que
// l'horloge commune (`AvClock`) utilise pour le placer au bon endroit.
// Les objets COM de WASAPI restent sur le fil qui les a créés : `VoiceThread` ouvre, lit et ferme
// le micro sur son propre fil, l'image n'attend jamais le son.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use wasapi::{
    AudioCaptureClient, AudioClient, DeviceEnumerator, Direction, Handle, Role, SampleType,
    StreamMode, WasapiError, WaveFormat, initialize_mta,
};

use crate::features::recording::domain::av_clock::VOICE_SAMPLE_RATE;
use crate::features::recording::{
    AudioPacket, AudioSink, Microphone, MicrophoneError, MicrophoneRead, SharedClock, VoiceFeed,
    VoiceLoss, wait_for_sink,
};

/// Attente maximale d'un paquet avant de rendre la main pour vérifier l'arrêt.
const READ_TIMEOUT_MS: u32 = 100;
/// Combien de temps attendre l'ouverture du micro avant d'enregistrer sans voix.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
/// Octets d'un échantillon mono 16 bits.
const BYTES_PER_FRAME: usize = 2;

// Codes d'erreur Windows (HRESULT) qui disent pourquoi le micro ne s'ouvre pas.
/// `E_ACCESSDENIED` : les paramètres de confidentialité bloquent le micro.
const HRESULT_ACCESS_DENIED: i32 = 0x8007_0005_u32 as i32;
/// `E_NOTFOUND` : aucun périphérique de capture par défaut.
const HRESULT_NOT_FOUND: i32 = 0x8007_0490_u32 as i32;
/// `AUDCLNT_E_DEVICE_INVALIDATED` : le périphérique vient d'être débranché.
const HRESULT_DEVICE_INVALIDATED: i32 = 0x8889_0004_u32 as i32;

/// Ce que dit le code d'erreur de Windows sur l'échec d'ouverture du micro.
fn classify_hresult(code: i32) -> MicrophoneError {
    match code {
        HRESULT_ACCESS_DENIED => MicrophoneError::AccessDenied,
        HRESULT_NOT_FOUND | HRESULT_DEVICE_INVALIDATED => MicrophoneError::NoDevice,
        _ => MicrophoneError::Open,
    }
}

fn classify_open_error(error: &WasapiError) -> MicrophoneError {
    match error {
        WasapiError::DeviceNotFound(_) => MicrophoneError::NoDevice,
        WasapiError::Windows(windows_error) => classify_hresult(windows_error.code().0),
        _ => MicrophoneError::Open,
    }
}

/// Le micro ouvert, prêt à lire ; le flux ne démarre qu'à la première lecture.
pub struct WasapiMicrophone {
    client: AudioClient,
    capture: AudioCaptureClient,
    event: Handle,
    started: bool,
}

impl WasapiMicrophone {
    /// Ouvre le micro par défaut : rôle « communications » d'abord (un micro-casque en fait
    /// souvent son périphérique de communication), puis rôle « console ».
    pub fn open() -> Result<Self, MicrophoneError> {
        Self::try_open().map_err(|error| {
            let kind = classify_open_error(&error);
            log_failure(&format!(
                "ouverture du micro impossible ({kind:?}, {error})"
            ));
            kind
        })
    }

    fn try_open() -> Result<Self, WasapiError> {
        let enumerator = DeviceEnumerator::new()?;
        let device = enumerator
            .get_default_device_for_role(Direction::Capture, Role::Communications)
            .or_else(|_| {
                enumerator.get_default_device_for_role(Direction::Capture, Role::Console)
            })?;
        let mut client = device.get_iaudioclient()?;
        let format = WaveFormat::new(16, 16, SampleType::Int, VOICE_SAMPLE_RATE as usize, 1, None);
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
        })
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
            .as_chunks::<BYTES_PER_FRAME>()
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
}

impl VoiceThread {
    /// Ouvre le micro sur un nouveau fil ; `Err` si aucun micro n'est exploitable (la vidéo
    /// partira alors sans voix). Le son ne commence qu'à l'arrivée de l'encodeur.
    pub fn open(clock: SharedClock) -> Result<Self, MicrophoneError> {
        let stop = Arc::new(AtomicBool::new(false));
        let (opened_tx, opened_rx) = mpsc::sync_channel(1);
        let (sink_port, sink_rx) = mpsc::channel();
        let loss = VoiceLoss::default();
        let job = VoiceJob {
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
        };
        match opened_rx.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(())) => Ok(thread),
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
    clock: SharedClock,
    loss: VoiceLoss,
    stop: Arc<AtomicBool>,
}

fn voice_main(
    job: VoiceJob,
    opened: &mpsc::SyncSender<Result<(), MicrophoneError>>,
    sinks: &Receiver<Box<dyn AudioSink>>,
) {
    if initialize_mta().is_err() {
        let _ = opened.send(Err(MicrophoneError::Open));
        return;
    }
    let mut microphone = match WasapiMicrophone::open() {
        Ok(microphone) => microphone,
        Err(error) => {
            let _ = opened.send(Err(error));
            return;
        }
    };
    let _ = opened.send(Ok(()));
    // Sans encodeur (démarrage échoué, voix refusée, arrêt), le fil s'arrête ici.
    let Some(sink) = wait_for_sink(sinks, &job.stop, &job.loss) else {
        return;
    };
    let mut feed = VoiceFeed::new(job.clock, sink).with_loss(job.loss);
    if let Err(error) = feed.run(&mut microphone, &job.stop) {
        log_failure(&format!("la voix s'arrête ({error:?})"));
    }
}

/// Seule la raison technique va au journal, sans nom de périphérique.
fn log_failure(reason: &str) {
    eprintln!("micro : {reason}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnait_l_acces_refuse_par_windows() {
        assert_eq!(
            classify_hresult(HRESULT_ACCESS_DENIED),
            MicrophoneError::AccessDenied
        );
    }

    #[test]
    fn reconnait_l_absence_de_micro() {
        assert_eq!(
            classify_hresult(HRESULT_NOT_FOUND),
            MicrophoneError::NoDevice
        );
        assert_eq!(
            classify_hresult(HRESULT_DEVICE_INVALIDATED),
            MicrophoneError::NoDevice
        );
    }

    #[test]
    fn un_autre_code_reste_une_ouverture_impossible() {
        assert_eq!(
            classify_hresult(0x8000_4005_u32 as i32),
            MicrophoneError::Open
        );
    }
}
