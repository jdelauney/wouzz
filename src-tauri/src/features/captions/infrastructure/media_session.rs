// Une session Media Foundation pour le fil qui lit une vidéo : COM initialisé pour ce fil, et Media
// Foundation démarré pour tout le processus. Media Foundation et le MTA sont partagés avec l'encodeur de
// `windows-capture`, qui travaille sur d'autres fils. Un arrêt (`MFShutdown`, fin du dernier fil MTA)
// fait par une lecture pendant qu'un encodeur se crée pourrait être la cause de l'échec `0xC00D6D60` :
// cause supposée, non démontrée. L'encodeur passe par le MediaTranscoder de WinRT, et MFStartup et
// MFShutdown sont comptés. Le verrou autour de `VideoEncoder::new` (`CREATION`) est la protection
// principale ; MFStartup reste fait une fois par processus, par précaution. Aucun `MFShutdown` ici.

use std::sync::OnceLock;

use windows::Win32::Media::MediaFoundation::{MF_VERSION, MFSTARTUP_FULL, MFStartup};
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoIncrementMTAUsage, CoInitializeEx, CoUninitialize,
};

/// Le démarrage de Media Foundation, fait une seule fois pour le processus (réussi ou non).
static PROCESS_SESSION: OnceLock<windows::core::Result<()>> = OnceLock::new();

pub struct MediaSession {
    /// COM n'a pas pu s'initialiser dans ce mode (le fil l'était déjà autrement) : rien à défaire.
    com_initialized: bool,
}

impl MediaSession {
    pub fn start() -> windows::core::Result<Self> {
        // SAFETY : initialisation de COM pour le fil appelant ; `Drop` la défait.
        let com_initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let session = Self { com_initialized };
        // En cas d'échec, `session` se défait en sortant : COM est rendu.
        process_session()?;
        Ok(session)
    }
}

/// Démarre Media Foundation une fois pour tout le processus, et garde le MTA vivant.
fn process_session() -> windows::core::Result<()> {
    PROCESS_SESSION
        .get_or_init(|| {
            // SAFETY : compteur d'usage du MTA, jamais rendu : le MTA reste actif même sans fil MTA.
            let _kept = unsafe { CoIncrementMTAUsage() };
            // SAFETY : démarrage de Media Foundation pour le processus ; jamais arrêté ici.
            unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) }
        })
        .clone()
}

impl Drop for MediaSession {
    fn drop(&mut self) {
        // SAFETY : apparié à l'initialisation faite dans `start` ; Media Foundation reste démarré.
        if self.com_initialized {
            unsafe { CoUninitialize() };
        }
    }
}
