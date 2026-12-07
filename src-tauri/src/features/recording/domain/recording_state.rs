// États d'un enregistrement et leurs transitions : prêt → compte à rebours → en cours ⇄ en pause → arrêt → prêt.
// Contient aussi les seuils d'espace disque : règles pures, sans lecture du disque.

const MEGABYTE: u64 = 1024 * 1024;
/// Sous cet espace libre, un enregistrement ne démarre pas : il s'arrêterait au bout de quelques secondes.
const START_MIN_FREE_BYTES: u64 = 1024 * MEGABYTE;
/// Sous cet espace libre, l'enregistrement s'arrête : l'encodeur garde la place de finaliser le fichier.
const STOP_MIN_FREE_BYTES: u64 = 500 * MEGABYTE;

/// Les seuils d'espace libre d'un enregistrement (en octets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskLimits {
    start_min_free: u64,
    stop_min_free: u64,
}

impl Default for DiskLimits {
    fn default() -> Self {
        Self {
            start_min_free: START_MIN_FREE_BYTES,
            stop_min_free: STOP_MIN_FREE_BYTES,
        }
    }
}

impl DiskLimits {
    /// Un seul seuil pour le démarrage et l'arrêt (réglage de développement, en mégaoctets).
    pub fn uniform_megabytes(megabytes: u64) -> Self {
        let bytes = megabytes.saturating_mul(MEGABYTE);
        Self {
            start_min_free: bytes,
            stop_min_free: bytes,
        }
    }

    /// Y a-t-il assez de place pour commencer un enregistrement ?
    pub fn can_start(self, free_bytes: u64) -> bool {
        free_bytes >= self.start_min_free
    }

    /// Faut-il arrêter l'enregistrement en cours, faute de place ?
    pub fn must_stop(self, free_bytes: u64) -> bool {
        free_bytes < self.stop_min_free
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingState {
    Ready,
    Countdown,
    Recording,
    /// L'enregistrement est suspendu : ni image ni son n'entrent dans la vidéo.
    Paused,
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

    /// On peut arrêter en cours d'enregistrement comme en pause : la vidéo garde ce qui précède.
    pub fn begin_stopping(self) -> Result<Self, InvalidTransition> {
        match self {
            Self::Recording | Self::Paused => Ok(Self::Stopping),
            other => Err(InvalidTransition { from: other }),
        }
    }

    pub fn pause(self) -> Result<Self, InvalidTransition> {
        self.move_from(Self::Recording, Self::Paused)
    }

    pub fn resume(self) -> Result<Self, InvalidTransition> {
        self.move_from(Self::Paused, Self::Recording)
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

    /// Une prise est en cours : en train d'enregistrer ou en pause.
    pub fn is_recording(self) -> bool {
        matches!(self, Self::Recording | Self::Paused)
    }

    pub fn is_paused(self) -> bool {
        self == Self::Paused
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
    fn pause_and_resume_only_in_their_own_state() {
        let paused = RecordingState::Recording.pause();
        assert_eq!(paused, Ok(RecordingState::Paused));
        assert_eq!(
            paused.and_then(RecordingState::resume),
            Ok(RecordingState::Recording)
        );
        assert!(RecordingState::Paused.pause().is_err());
        assert!(RecordingState::Recording.resume().is_err());
        assert!(RecordingState::Ready.pause().is_err());
    }

    #[test]
    fn a_paused_recording_can_be_stopped() {
        assert_eq!(
            RecordingState::Paused.begin_stopping(),
            Ok(RecordingState::Stopping)
        );
        assert!(RecordingState::Paused.is_recording());
    }

    #[test]
    fn start_needs_one_gigabyte_free() {
        let limits = DiskLimits::default();
        assert!(limits.can_start(1024 * MEGABYTE));
        assert!(!limits.can_start(1024 * MEGABYTE - 1));
        assert!(!limits.can_start(0));
    }

    #[test]
    fn recording_stops_under_500_megabytes_free() {
        let limits = DiskLimits::default();
        assert!(!limits.must_stop(500 * MEGABYTE));
        assert!(limits.must_stop(500 * MEGABYTE - 1));
        assert!(limits.must_stop(0));
    }

    #[test]
    fn uniform_limit_serves_both_checks() {
        let limits = DiskLimits::uniform_megabytes(200);
        assert!(limits.can_start(200 * MEGABYTE));
        assert!(!limits.can_start(200 * MEGABYTE - 1));
        assert!(limits.must_stop(200 * MEGABYTE - 1));
        assert!(!limits.must_stop(200 * MEGABYTE));
    }

    #[test]
    fn failed_start_goes_back_to_ready() {
        assert_eq!(
            RecordingState::Countdown.cancel_start(),
            RecordingState::Ready
        );
    }
}
