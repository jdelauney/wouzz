// Voix muette pour « Enregistrer sans voix » avec le son du PC : elle donne à `VoiceFeed` une source
// qui « disparaît » dès que l'horloge a son origine (la première image), ce qui fait écrire du
// silence au rythme de l'horloge ; le mélange y ajoute le son du PC comme à une voix.

use std::sync::PoisonError;
use std::thread;
use std::time::Duration;

use crate::features::recording::{Microphone, MicrophoneError, MicrophoneRead, SharedClock};

/// Pas d'attente avant de revoir si l'horloge a son origine.
const POLL: Duration = Duration::from_millis(5);

pub(super) struct SilentVoice(SharedClock);

impl SilentVoice {
    pub(super) fn new(clock: SharedClock) -> Self {
        Self(clock)
    }
}

impl Microphone for SilentVoice {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        let origin = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .origin();
        if origin.is_some() {
            return Err(MicrophoneError::Read);
        }
        thread::sleep(POLL);
        Ok(MicrophoneRead::Idle)
    }
}
