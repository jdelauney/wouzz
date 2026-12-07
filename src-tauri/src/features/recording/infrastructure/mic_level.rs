// La jauge du micro (accueil, panneau) : ouvre le micro donné (par défaut : celui de Windows) avec le même code que l'enregistrement
// (`WasapiMicrophone`), lit son niveau de crête et le rend 20 fois par seconde à `on_event`.
// Rien n'est gardé : aucun son n'est écrit, chaque paquet est réduit à un nombre puis oublié.
// Les objets COM de WASAPI restent sur le fil qui les a créés : le fil de la jauge ouvre, lit et
// ferme le micro. `stop` ne bloque jamais : il lève un drapeau, le fil se ferme seul en moins de
// 100 ms et le voyant de confidentialité de Windows s'éteint.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use wasapi::initialize_mta;

use super::microphone::WasapiMicrophone;
use crate::features::recording::{Microphone, MicrophoneChoice, MicrophoneError, MicrophoneRead};

/// 20 envois par seconde : assez fluide pour une voix, peu d'événements entre le cœur et la fenêtre.
const LEVEL_INTERVAL: Duration = Duration::from_millis(50);
/// Sous ce niveau (en dB, par rapport au maximum), la jauge reste vide : bruit de fond d'une pièce.
const SILENCE_FLOOR_DB: f32 = -50.0;
const FULL_SCALE: f32 = 32768.0;

/// Ce que la jauge apprend à l'accueil ; la charge de l'événement Tauri `mic-check`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MicCheckEvent {
    /// Le micro par défaut est ouvert : son nom, puis des niveaux.
    Ready {
        name: String,
    },
    /// Niveau de crête depuis le dernier envoi, de 0 (silence) à 1 (voix très forte).
    Level {
        level: f32,
    },
    NoMicrophone,
    AccessDenied,
}

impl MicCheckEvent {
    fn from_open_error(error: MicrophoneError) -> Self {
        match error {
            MicrophoneError::AccessDenied => Self::AccessDenied,
            _ => Self::NoMicrophone,
        }
    }
}

/// Niveau d'affichage d'un paquet : la crête (échantillon le plus fort) en échelle logarithmique,
/// comme l'oreille l'entend, de 0 (silence) à 1 (pleine échelle).
pub fn display_level(samples: &[i16]) -> f32 {
    let peak = samples
        .iter()
        .map(|sample| f32::from(sample.unsigned_abs()))
        .fold(0.0, f32::max);
    if peak <= 0.0 {
        return 0.0;
    }
    let decibels = 20.0 * (peak / FULL_SCALE).log10();
    ((decibels - SILENCE_FLOOR_DB) / -SILENCE_FLOOR_DB).clamp(0.0, 1.0)
}

/// La jauge en marche. La lâcher (ou `stop`) ferme le micro.
pub struct MicLevelMeter {
    stop: Arc<AtomicBool>,
}

impl MicLevelMeter {
    /// La jauge du micro par défaut de Windows (accueil).
    pub fn start<F>(on_event: F) -> Result<Self, String>
    where
        F: Fn(MicCheckEvent) + Send + 'static,
    {
        Self::start_for(MicrophoneChoice::Default, on_event)
    }

    /// Démarre le fil de la jauge sur ce micro ; `on_event` est appelé depuis ce fil, au plus un
    /// événement après `stop`. Si le micro choisi manque, le micro par défaut le remplace (comme
    /// à l'enregistrement).
    pub fn start_for<F>(choice: MicrophoneChoice, on_event: F) -> Result<Self, String>
    where
        F: Fn(MicCheckEvent) + Send + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        thread::Builder::new()
            .name("mic-level".to_string())
            .spawn(move || run_meter(&choice, &Emitter::new(&on_event, &thread_stop)))
            .map_err(|error| format!("fil de la jauge du micro : {error}"))?;
        Ok(Self { stop })
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }
}

impl Drop for MicLevelMeter {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Envoie les événements tant que la jauge n'est pas arrêtée : un créateur qui a quitté l'étape ne
/// reçoit plus rien d'un fil qui finit de se fermer.
struct Emitter<'a> {
    on_event: &'a dyn Fn(MicCheckEvent),
    stop: &'a AtomicBool,
}

impl<'a> Emitter<'a> {
    fn new(on_event: &'a dyn Fn(MicCheckEvent), stop: &'a AtomicBool) -> Self {
        Self { on_event, stop }
    }

    fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    fn send(&self, event: MicCheckEvent) {
        if !self.is_stopped() {
            (self.on_event)(event);
        }
    }
}

fn run_meter(choice: &MicrophoneChoice, emitter: &Emitter) {
    if initialize_mta().is_err() {
        emitter.send(MicCheckEvent::NoMicrophone);
        return;
    }
    match WasapiMicrophone::open_choice(choice) {
        Ok(mut microphone) => {
            emitter.send(MicCheckEvent::Ready {
                name: microphone.device_name().to_string(),
            });
            pump_levels(&mut microphone, emitter);
        }
        Err(error) => emitter.send(MicCheckEvent::from_open_error(error)),
    }
}

/// Lit le micro jusqu'à l'arrêt, et envoie la crête de chaque tranche de 50 ms.
fn pump_levels(microphone: &mut dyn Microphone, emitter: &Emitter) {
    let mut peak = 0.0_f32;
    let mut last_sent = Instant::now();
    while !emitter.is_stopped() {
        match microphone.read() {
            Ok(MicrophoneRead::Packet(packet) | MicrophoneRead::DoubtfulTime(packet)) => {
                peak = peak.max(display_level(&packet.samples));
            }
            Ok(MicrophoneRead::Idle) => {}
            // Micro débranché en cours de route : la fenêtre repasse à « aucun micro ».
            Ok(MicrophoneRead::Ended) | Err(_) => {
                emitter.send(MicCheckEvent::NoMicrophone);
                return;
            }
        }
        if last_sent.elapsed() >= LEVEL_INTERVAL {
            emitter.send(MicCheckEvent::Level { level: peak });
            peak = 0.0;
            last_sent = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_silence_donne_une_jauge_vide() {
        assert_eq!(display_level(&[]), 0.0);
        assert_eq!(display_level(&[0, 0, 0]), 0.0);
    }

    #[test]
    fn la_pleine_echelle_remplit_la_jauge() {
        assert_eq!(display_level(&[i16::MIN]), 1.0);
        assert!((display_level(&[i16::MAX]) - 1.0).abs() < 0.001);
    }

    #[test]
    fn la_crete_compte_quel_que_soit_le_signe() {
        assert_eq!(display_level(&[100, -3000, 20]), display_level(&[3000]));
    }

    #[test]
    fn une_voix_normale_bouge_la_jauge_et_un_souffle_la_laisse_vide() {
        // Environ -20 dB (voix) : bien au-dessus du bas de la jauge ; environ -60 dB : en dessous.
        let voice = display_level(&[3277]);
        assert!(voice > 0.5 && voice < 0.7, "voix : {voice}");
        assert_eq!(display_level(&[32]), 0.0);
    }
}
