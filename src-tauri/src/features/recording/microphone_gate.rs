// Le contrôle du micro AVANT le compte à rebours : le micro par défaut est-il exploitable ? Sinon, le
// créateur choisit d'enregistrer sans voix ou d'annuler. Le verrou de la session n'est jamais tenu
// ici : la fenêtre peut attendre aussi longtemps que le créateur réfléchit.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::MicrophoneError;

/// État du micro par défaut de Windows, tel que la sonde l'a trouvé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicStatus {
    Available,
    /// Aucun micro branché (ou impossible à ouvrir pour une autre raison).
    NoMicrophone,
    /// Windows refuse l'accès au micro aux applications de bureau.
    AccessDenied,
}

impl MicStatus {
    /// L'état que révèle un échec d'ouverture du micro.
    pub fn from_open_error(error: MicrophoneError) -> Self {
        match error {
            MicrophoneError::AccessDenied => Self::AccessDenied,
            _ => Self::NoMicrophone,
        }
    }
}

/// La réponse du créateur à l'avertissement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicChoice {
    RecordWithoutVoice,
    Cancel,
}

/// Ce que le contrôle du micro décide pour le démarrage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePlan {
    WithVoice,
    WithoutVoice,
    Cancelled,
}

/// Regarde le micro par défaut sans rien enregistrer ; l'adaptateur Windows est `WasapiProbe`, les
/// tests utilisent une doublure.
pub trait MicrophoneProbe: Send + Sync {
    fn check(&self) -> MicStatus;
}

/// Demande au créateur quoi faire d'un micro inutilisable ; l'adaptateur Tauri est
/// `MicWarningWindow`, les tests utilisent une doublure.
pub trait MicrophonePrompt: Send + Sync {
    /// Affiche l'avertissement de cet état et rend la main quand le créateur a répondu.
    fn ask(&self, status: MicStatus) -> MicChoice;
    /// Ramène l'avertissement déjà ouvert au premier plan (un second « Démarrer » pendant qu'il attend).
    fn bring_to_front(&self);
}

/// Contrôle du micro d'un démarrage : sonde, puis avertissement si besoin. Un seul avertissement
/// à la fois.
pub struct MicrophoneGate {
    probe: Arc<dyn MicrophoneProbe>,
    prompt: Arc<dyn MicrophonePrompt>,
    is_asking: AtomicBool,
}

/// Rend la place d'avertissement même si le contrôle s'interrompt en route.
struct AskingGuard<'a>(&'a AtomicBool);

impl Drop for AskingGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl MicrophoneGate {
    pub fn new(probe: Arc<dyn MicrophoneProbe>, prompt: Arc<dyn MicrophonePrompt>) -> Self {
        Self {
            probe,
            prompt,
            is_asking: AtomicBool::new(false),
        }
    }

    /// Décide comment démarrer ; `None` si un contrôle est déjà en cours (l'avertissement ouvert
    /// revient alors au premier plan, et ce second appui est ignoré).
    pub fn decide(&self) -> Option<VoicePlan> {
        if self.is_asking.swap(true, Ordering::AcqRel) {
            self.prompt.bring_to_front();
            return None;
        }
        let _guard = AskingGuard(&self.is_asking);
        Some(self.plan_for(self.probe.check()))
    }

    fn plan_for(&self, status: MicStatus) -> VoicePlan {
        if status == MicStatus::Available {
            return VoicePlan::WithVoice;
        }
        match self.prompt.ask(status) {
            MicChoice::RecordWithoutVoice => VoicePlan::WithoutVoice,
            MicChoice::Cancel => VoicePlan::Cancelled,
        }
    }
}
