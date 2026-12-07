// Le fil de la voix : il ouvre le micro choisi (ou la voix muette), attend l'encodeur que la capture
// lui donne, puis lit le micro jusqu'à l'arrêt. Les objets COM de WASAPI restent sur ce fil, qui les crée.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use wasapi::initialize_mta;

use super::microphone::{WasapiMicrophone, log_failure};
use crate::features::recording::{
    AudioSink, Microphone, MicrophoneChoice, MicrophoneError, SharedClock, VoiceFeed, VoiceLoss,
    wait_for_sink,
};

/// Combien de temps attendre l'ouverture du micro avant d'enregistrer sans voix.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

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
