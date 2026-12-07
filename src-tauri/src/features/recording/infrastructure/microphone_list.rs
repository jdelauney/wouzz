// Les micros de capture actifs, lus par WASAPI (`wasapi` 0.28) : identifiant Windows et nom affiché.
// L'énumération passe par COM et peut être lente : elle ne se lance jamais sur le fil principal, mais
// sur un fil à part, qui dépose le résultat dans `MicrophoneOption`.

use wasapi::{DeviceEnumerator, Direction, initialize_mta};

use crate::features::recording::MicrophoneEntry;

/// D'où vient la liste des micros branchés (le réel est WASAPI ; les tests passent une doublure).
pub trait MicrophoneList: Send + Sync {
    fn list(&self) -> Vec<MicrophoneEntry>;
}

pub struct WasapiMicrophoneList;

impl MicrophoneList for WasapiMicrophoneList {
    /// Liste vide si Windows ne répond pas : le panneau n'offre alors que le micro par défaut.
    fn list(&self) -> Vec<MicrophoneEntry> {
        read_active_capture_devices().unwrap_or_else(|error| {
            eprintln!("micro : liste des micros impossible ({error})");
            Vec::new()
        })
    }
}

fn read_active_capture_devices() -> Result<Vec<MicrophoneEntry>, wasapi::WasapiError> {
    // Chaque fil qui parle à COM l'initialise ; une initialisation déjà faite n'est pas une erreur ici.
    let _ = initialize_mta();
    let collection = DeviceEnumerator::new()?.get_device_collection(Direction::Capture)?;
    let mut devices = Vec::new();
    for device in &collection {
        let device = device?;
        // Un micro dont l'identifiant ou le nom se lit mal est simplement absent de la liste.
        if let (Ok(id), Ok(name)) = (device.get_id(), device.get_friendlyname()) {
            devices.push(MicrophoneEntry { id, name });
        }
    }
    Ok(devices)
}
