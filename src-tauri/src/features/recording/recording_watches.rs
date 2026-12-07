// Les surveillances d'un enregistrement en cours : le micro qui disparaît (la vidéo continue sans
// voix), la capture qui s'arrête (l'enregistrement s'arrête), et l'icône de haut-parleur de la barre
// qui suit le son du PC. Les fils de surveillance ne tiennent pas le verrou de la session : ils
// rappellent le service (`recording_service.rs`) quand il faut.

use std::sync::Arc;

use super::capture_watch::CaptureWatch;
use super::recording_service::RecordingService;
use super::{Notice, StopAction, SystemSoundState, VoiceLossKind};

impl RecordingService {
    /// Un micro qui disparaît ne coûte pas la vidéo : l'icône de la barre se barre et une
    /// notification le dit. Elle ne bloque pas l'enregistrement, qui continue sans voix.
    pub(super) fn start_voice_watch(&self) -> CaptureWatch {
        let shared = self.shared.clone();
        let announced = self.shared.clone();
        let controls = Arc::clone(&self.controls);
        let notifier = Arc::clone(&self.notifier);
        CaptureWatch::start(
            self.capture_check_interval,
            move || shared.has_lost_voice(),
            move || {
                controls.set_voice(false);
                if let Some(kind) = announced.voice_loss_waiting() {
                    notifier.notify(voice_notice(kind));
                }
            },
        )
    }

    /// L'icône de haut-parleur de la barre suit le son du PC de la vidéo ; sans sortie son, une
    /// notification dit que la vidéo part sans lui.
    pub(super) fn announce_system_sound(&self, state: SystemSoundState) {
        self.controls
            .set_system_sound(state == SystemSoundState::Recorded);
        if state == SystemSoundState::Unavailable {
            self.notifier.notify(Notice::SystemSoundUnavailable);
        }
    }

    pub(super) fn start_capture_watch(&self, stop: StopAction) -> CaptureWatch {
        let shared = self.shared.clone();
        let notifier = Arc::clone(&self.notifier);
        CaptureWatch::start(
            self.capture_check_interval,
            move || shared.has_capture_ended(),
            move || {
                // Le message ne part que si la vidéo est bien gardée : il le promet.
                if stop() {
                    notifier.notify(Notice::CaptureStopped);
                }
            },
        )
    }
}

/// Le message qui dit pourquoi la voix manque : micro débranché en cours de route, ou voix
/// indisponible dès le départ (la vidéo part alors sans voix).
fn voice_notice(kind: VoiceLossKind) -> Notice {
    match kind {
        VoiceLossKind::Disappeared => Notice::MicrophoneLost,
        VoiceLossKind::Unavailable => Notice::VoiceUnavailable,
    }
}
