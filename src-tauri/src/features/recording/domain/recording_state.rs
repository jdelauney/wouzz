// États d'un enregistrement et leurs transitions : prêt → compte à rebours → en cours → arrêt → prêt.
// Le compte à rebours n'est pas encore affiché (il arrive avec la barre d'enregistrement) : l'état
// existe déjà pour que la machine ne change pas à ce moment-là.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingState {
    Ready,
    Countdown,
    Recording,
    Stopping,
}

/// Une transition refusée : l'état courant ne la permet pas (par exemple démarrer deux fois).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidTransition {
    pub from: RecordingState,
}

impl RecordingState {
    pub fn begin_countdown(self) -> Result<Self, InvalidTransition> {
        self.move_from(Self::Ready, Self::Countdown)
    }

    pub fn begin_recording(self) -> Result<Self, InvalidTransition> {
        self.move_from(Self::Countdown, Self::Recording)
    }

    pub fn begin_stopping(self) -> Result<Self, InvalidTransition> {
        self.move_from(Self::Recording, Self::Stopping)
    }

    pub fn finish(self) -> Result<Self, InvalidTransition> {
        self.move_from(Self::Stopping, Self::Ready)
    }

    /// Abandon d'un démarrage qui n'a pas abouti (compte à rebours ou démarrage de la capture).
    pub fn cancel_start(self) -> Self {
        match self {
            Self::Countdown | Self::Recording => Self::Ready,
            other => other,
        }
    }

    pub fn is_recording(self) -> bool {
        self == Self::Recording
    }

    fn move_from(self, expected: Self, next: Self) -> Result<Self, InvalidTransition> {
        if self == expected {
            Ok(next)
        } else {
            Err(InvalidTransition { from: self })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_cycle_returns_to_ready() {
        let state = RecordingState::Ready
            .begin_countdown()
            .and_then(RecordingState::begin_recording)
            .and_then(RecordingState::begin_stopping)
            .and_then(RecordingState::finish);
        assert_eq!(state, Ok(RecordingState::Ready));
    }

    #[test]
    fn cannot_start_twice() {
        let recording = RecordingState::Recording;
        assert_eq!(
            recording.begin_countdown(),
            Err(InvalidTransition { from: recording })
        );
    }

    #[test]
    fn cannot_stop_when_ready() {
        assert!(RecordingState::Ready.begin_stopping().is_err());
    }

    #[test]
    fn failed_start_goes_back_to_ready() {
        assert_eq!(
            RecordingState::Countdown.cancel_start(),
            RecordingState::Ready
        );
    }
}
