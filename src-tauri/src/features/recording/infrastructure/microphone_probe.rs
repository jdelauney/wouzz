// La sonde d'avant le compte à rebours : ouvre le micro par défaut un instant, puis le referme.
// Elle le fait sur un fil à part, qui initialise COM lui-même et le rend en finissant.

use std::thread;

use wasapi::initialize_mta;

use super::microphone::WasapiMicrophone;
use crate::features::recording::{MicStatus, MicrophoneError, MicrophoneProbe};

pub struct WasapiProbe;

impl MicrophoneProbe for WasapiProbe {
    fn check(&self) -> MicStatus {
        match thread::spawn(probe_default_microphone).join() {
            Ok(status) => status,
            Err(_) => {
                eprintln!("micro : sonde du micro interrompue");
                MicStatus::NoMicrophone
            }
        }
    }
}

fn probe_default_microphone() -> MicStatus {
    if initialize_mta().is_err() {
        return MicStatus::from_open_error(MicrophoneError::Open);
    }
    // Ouvert sans être démarré, le micro se referme en quittant la fonction : rien n'est enregistré.
    match WasapiMicrophone::open() {
        Ok(_microphone) => MicStatus::Available,
        Err(error) => MicStatus::from_open_error(error),
    }
}
