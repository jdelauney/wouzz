// Le son du PC : la sortie son par défaut de Windows, captée par WASAPI en « loopback » (`wasapi`
// 0.28), sur son propre fil comme le micro. Chaque paquet garde l'instant QPC de sa capture et est
// posé sur la ligne de temps commune (`SystemTrack`) ; la voie du son le mélange à la voix.
// Quand rien ne joue, Windows n'envoie aucun paquet : la lecture rend `Idle` au bout de 100 ms et la
// voie du son comble de silence, elle n'attend jamais. Si la sortie change (casque débranché), la
// lecture échoue : le fil s'arrête et la suite du son du PC est muette, la voix continue.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use wasapi::{DeviceEnumerator, Direction, WasapiError, initialize_mta};

use super::microphone::WasapiMicrophone;
use super::microphone_open_error::classify_open_error;
use crate::features::recording::domain::audio_mix::{SharedTrack, SystemTrack, lock_track};
use crate::features::recording::{
    AudioPacket, Microphone, MicrophoneError, MicrophoneRead, SharedClock,
};

/// Combien de temps attendre l'ouverture de la sortie son avant d'enregistrer sans.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

/// Le fil du son du PC : ouvre la sortie par défaut, puis dépose ses paquets dans la piste.
pub struct SystemSoundThread {
    stop: Arc<AtomicBool>,
    track: SharedTrack,
    handle: Option<JoinHandle<()>>,
}

impl SystemSoundThread {
    /// Ouvre la sortie son par défaut sur un nouveau fil ; `Err` si elle n'est pas exploitable (la
    /// vidéo partira alors sans le son du PC).
    pub fn open(clock: SharedClock) -> Result<Self, MicrophoneError> {
        let stop = Arc::new(AtomicBool::new(false));
        let track: SharedTrack = Arc::new(Mutex::new(SystemTrack::default()));
        let (opened_tx, opened_rx) = mpsc::sync_channel(1);
        let job = (clock, Arc::clone(&track), Arc::clone(&stop));
        let handle = thread::spawn(move || system_main(job, &opened_tx));
        let mut thread = Self {
            stop,
            track,
            handle: Some(handle),
        };
        match opened_rx.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(())) => Ok(thread),
            Ok(Err(error)) => Err(error),
            Err(_) => {
                // Ouverture bloquée : le fil est détaché, il s'arrêtera seul (`stop` levé).
                thread.stop.store(true, Ordering::Release);
                thread.handle = None;
                Err(MicrophoneError::Open)
            }
        }
    }

    /// La piste où arrive le son du PC, à donner à la voie du son.
    pub fn track(&self) -> SharedTrack {
        Arc::clone(&self.track)
    }

    /// Arrête la lecture et attend la fin du fil (la sortie est alors relâchée).
    pub fn stop(self) {
        drop(self);
    }
}

impl Drop for SystemSoundThread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

type SystemJob = (SharedClock, SharedTrack, Arc<AtomicBool>);

fn system_main(job: SystemJob, opened: &mpsc::SyncSender<Result<(), MicrophoneError>>) {
    if initialize_mta().is_err() {
        let _ = opened.send(Err(MicrophoneError::Open));
        return;
    }
    let mut loopback = match open_default_output() {
        Ok(loopback) => loopback,
        Err(error) => {
            let _ = opened.send(Err(error));
            return;
        }
    };
    let _ = opened.send(Ok(()));
    let (clock, track, stop) = job;
    while !stop.load(Ordering::Acquire) {
        match loopback.read() {
            Ok(MicrophoneRead::Packet(packet)) => deposit(&clock, &track, &packet, true),
            Ok(MicrophoneRead::DoubtfulTime(packet)) => deposit(&clock, &track, &packet, false),
            Ok(MicrophoneRead::Idle) => {}
            Ok(MicrophoneRead::Ended) | Err(_) => break,
        }
    }
}

/// Pose un paquet sur la piste, à l'origine commune de la vidéo et sans les pauses.
fn deposit(clock: &SharedClock, track: &SharedTrack, packet: &AudioPacket, stamp_known: bool) {
    let clock = clock
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let qpc = stamp_known.then_some(packet.qpc_start);
    lock_track(track).push_on_clock(&clock, qpc, &packet.samples);
}

/// La sortie son par défaut, ouverte en capture « loopback ».
fn open_default_output() -> Result<WasapiMicrophone, MicrophoneError> {
    try_open_default_output().map_err(|error| {
        let kind = classify_open_error(&error);
        eprintln!("son du PC : ouverture impossible ({kind:?}, {error})");
        kind
    })
}

fn try_open_default_output() -> Result<WasapiMicrophone, WasapiError> {
    let enumerator = DeviceEnumerator::new()?;
    let device = enumerator.get_default_device(Direction::Render)?;
    WasapiMicrophone::open_on(&device)
}
