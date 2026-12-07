// La sonde d'avant le compte à rebours : ouvre un instant le micro que l'enregistrement va prendre
// (le choisi, sinon le défaut ; même code d'ouverture que la voix, donc même repli), puis le referme.
// Elle le fait sur un fil à part, qui initialise COM lui-même et le rend en finissant.

use std::thread;

use wasapi::initialize_mta;

use super::microphone::WasapiMicrophone;
use crate::features::recording::{
    MicStatus, MicrophoneChoice, MicrophoneError, MicrophoneOption, MicrophoneProbe,
};

pub struct WasapiProbe {
    option: MicrophoneOption,
}

impl WasapiProbe {
    pub fn new(option: MicrophoneOption) -> Self {
        Self { option }
    }
}

impl MicrophoneProbe for WasapiProbe {
    fn check(&self) -> MicStatus {
        // Le choix est lu ici : celui du moment de l'appui, le même que l'enregistreur lira.
        let choice = self.option.choice();
        match thread::spawn(move || probe_microphone(&choice)).join() {
            Ok(status) => status,
            Err(_) => {
                eprintln!("micro : sonde du micro interrompue");
                MicStatus::NoMicrophone
            }
        }
    }
}

fn probe_microphone(choice: &MicrophoneChoice) -> MicStatus {
    if initialize_mta().is_err() {
        return MicStatus::from_open_error(MicrophoneError::Open);
    }
    // Ouvert sans être démarré, le micro se referme en quittant la fonction : rien n'est enregistré.
    match WasapiMicrophone::open_choice(choice) {
        Ok(_microphone) => MicStatus::Available,
        Err(error) => MicStatus::from_open_error(error),
    }
}
