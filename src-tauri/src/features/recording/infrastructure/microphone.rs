// Le micro choisi (sinon le micro par défaut de Windows), lu par WASAPI (`wasapi` 0.28) en mode partagé, événementiel.
// Windows convertit lui-même vers 48 kHz, stéréo, 16 bits (`autoconvert`) : c'est le format de la
// piste AAC de la vidéo. Un micro mono est dupliqué sur les deux canaux par Windows ; un micro
// stéréo garde ses deux canaux. Chaque paquet garde l'instant QPC de sa capture, donné par WASAPI, que
// l'horloge commune (`AvClock`) utilise pour le placer au bon endroit.
// Le fil qui lit le micro pendant l'enregistrement (`VoiceThread`) est dans `voice_thread.rs` ; ce fichier-ci
// ouvre le micro et lit ses paquets. Son type et le port de l'encodeur gardent leur chemin ici (ré-export).

use wasapi::{
    AudioCaptureClient, AudioClient, Device, DeviceEnumerator, Direction, Handle, Role, SampleType,
    StreamMode, WasapiError, WaveFormat,
};

use super::microphone_open_error::classify_open_error;
pub use super::voice_thread::{SinkPort, VoiceThread};
use crate::features::recording::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use crate::features::recording::{
    AudioPacket, Microphone, MicrophoneChoice, MicrophoneError, MicrophoneRead,
};

/// Attente maximale d'un paquet avant de rendre la main pour vérifier l'arrêt.
const READ_TIMEOUT_MS: u32 = 100;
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

/// Seule la raison technique va au journal, sans nom de périphérique.
pub(super) fn log_failure(reason: &str) {
    eprintln!("micro : {reason}");
}
