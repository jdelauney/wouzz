// Option « Son du PC » : cochée ou non, en mémoire seulement. Jamais écrite sur le disque : à chaque
// lancement de Wouzz elle est décochée (aucun son du PC n'entre dans une vidéo par surprise).
// Le menu de l'icône la change ; l'enregistreur la lit au démarrage de chaque enregistrement.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Ce que la vidéo en cours fait du son du PC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemSoundState {
    /// Case décochée au démarrage : rien du PC n'entre dans la vidéo.
    #[default]
    Off,
    /// Case cochée et sortie son captée : le son du PC est dans la vidéo.
    Recorded,
    /// Case cochée, mais aucune sortie son exploitable : la vidéo part sans le son du PC.
    Unavailable,
}

impl SystemSoundState {
    /// Ce que la vidéo fait du son du PC : `wanted` la case cochée, `captured` la sortie son ouverte,
    /// `has_voice` une piste voix où le mélanger. Sans piste voix, rien à mélanger : le fil reste fermé.
    pub fn of(wanted: bool, captured: bool, has_voice: bool) -> Self {
        match (wanted, captured, has_voice) {
            (false, _, _) => Self::Off,
            (true, false, _) => Self::Unavailable,
            (true, true, false) => Self::Off,
            (true, true, true) => Self::Recorded,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SystemSoundOption {
    is_enabled: Arc<AtomicBool>,
}

impl SystemSoundOption {
    pub fn is_enabled(&self) -> bool {
        self.is_enabled.load(Ordering::Relaxed)
    }

    /// Pose l'option à cette valeur (le choix d'un préréglage).
    pub fn set(&self, is_enabled: bool) {
        self.is_enabled.store(is_enabled, Ordering::Relaxed);
    }

    /// Inverse l'option d'un seul geste et renvoie le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.is_enabled.fetch_xor(true, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_unchecked_and_toggles() {
        let option = SystemSoundOption::default();
        assert!(!option.is_enabled());
        assert!(option.toggle());
        assert!(option.is_enabled());
    }

    #[test]
    fn unchecked_option_gives_no_system_sound() {
        assert_eq!(
            SystemSoundState::of(false, true, true),
            SystemSoundState::Off
        );
    }

    #[test]
    fn checked_without_output_is_unavailable() {
        assert_eq!(
            SystemSoundState::of(true, false, true),
            SystemSoundState::Unavailable
        );
    }

    #[test]
    fn captured_output_is_recorded_even_when_the_voice_is_silent() {
        // Micro en échec : la voix muette reçoit le son du PC (spec § 5).
        assert_eq!(
            SystemSoundState::of(true, true, true),
            SystemSoundState::Recorded
        );
    }

    #[test]
    fn captured_output_without_voice_track_is_off() {
        assert_eq!(
            SystemSoundState::of(true, true, false),
            SystemSoundState::Off
        );
    }
}
