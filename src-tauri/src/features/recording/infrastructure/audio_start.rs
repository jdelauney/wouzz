// Le son de la vidéo qui démarre : ouvre la voix (micro ou voix muette) et le son du PC, et prépare
// leur lien avec la capture.

use std::sync::Arc;

use super::frame_writer::VoiceLink;
use super::microphone::VoiceThread;
use super::system_sound::SystemSoundThread;
use crate::features::recording::{MicrophoneChoice, SharedClock, SystemSoundState};

/// Le son de la vidéo qui démarre : la voix, le son du PC, et leur lien avec la capture.
pub(super) struct AudioStart {
    pub(super) voice: Option<VoiceThread>,
    pub(super) system: Option<SystemSoundThread>,
    pub(super) link: Option<VoiceLink>,
    pub(super) system_state: SystemSoundState,
    /// Le micro ne s'est pas ouvert alors que la voix était demandée : la voix muette le remplace.
    pub(super) voice_fallback: bool,
    /// Le nom du micro choisi quand il manquait et que le micro par défaut a pris sa place.
    pub(super) missing_microphone: Option<String>,
}

impl AudioStart {
    /// Vidéo sans aucun son.
    fn none(system_state: SystemSoundState) -> Self {
        Self {
            voice: None,
            system: None,
            link: None,
            system_state,
            voice_fallback: false,
            missing_microphone: None,
        }
    }
}

/// Ouvre la sortie son si la case est cochée, puis la voix : le micro choisi (sinon le défaut), ou une voix muette
/// quand le créateur enregistre sans voix ou que le micro ne s'ouvre pas, pour garder le son du PC.
/// Sans micro ni son du PC, la vidéo part sans voix (le créateur en a été averti avant le compte à
/// rebours). Sans sortie son, la voix part seule et l'état « indisponible » déclenche la notification.
pub(super) fn open_audio(
    clock: &SharedClock,
    is_voice_enabled: bool,
    with_system_sound: bool,
    choice: MicrophoneChoice,
) -> AudioStart {
    let system = with_system_sound
        .then(|| SystemSoundThread::open(Arc::clone(clock)).ok())
        .flatten();
    let chosen_name = choice.entry().map(|entry| entry.name.clone());
    let microphone = is_voice_enabled
        .then(|| VoiceThread::open(Arc::clone(clock), choice).ok())
        .flatten();
    let missing_microphone = microphone
        .as_ref()
        .filter(|voice| voice.is_chosen_missing())
        .and(chosen_name);
    let voice_fallback = is_voice_enabled && microphone.is_none();
    let voice = pick_voice(clock, microphone, system.as_ref());
    let system_state = SystemSoundState::of(with_system_sound, system.is_some(), voice.is_some());
    let Some(voice) = voice else {
        return AudioStart::none(system_state);
    };
    let Some(link) = voice_link(&voice, system.as_ref()) else {
        return AudioStart::none(SystemSoundState::Off);
    };
    AudioStart {
        voice: Some(voice),
        system,
        link: Some(link),
        system_state,
        voice_fallback,
        missing_microphone,
    }
}

/// La voix de la vidéo : le micro s'il s'est ouvert, sinon une voix muette pour garder le son du PC,
/// sinon rien.
fn pick_voice(
    clock: &SharedClock,
    microphone: Option<VoiceThread>,
    system: Option<&SystemSoundThread>,
) -> Option<VoiceThread> {
    microphone.or_else(|| {
        system
            .is_some()
            .then(|| VoiceThread::open_silent(Arc::clone(clock)).ok())
            .flatten()
    })
}

/// Le lien que la capture reçoit : le port de l'encodeur, la perte de voix et le son du PC.
fn voice_link(voice: &VoiceThread, system: Option<&SystemSoundThread>) -> Option<VoiceLink> {
    Some(VoiceLink {
        sink_port: voice.sink_port()?,
        loss: voice.loss.clone(),
        system: system.map(SystemSoundThread::track),
        copy: None,
    })
}
