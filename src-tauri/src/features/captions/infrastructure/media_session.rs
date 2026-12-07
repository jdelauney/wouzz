// Une session Media Foundation : COM puis Media Foundation démarrés pour le fil qui lit une vidéo,
// arrêtés à la fin. Chaque session est appariée à son arrêt, même si la lecture échoue.

use windows::Win32::Media::MediaFoundation::{MF_VERSION, MFSTARTUP_FULL, MFShutdown, MFStartup};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

pub struct MediaSession {
    /// COM n'a pas pu s'initialiser dans ce mode (le fil l'était déjà autrement) : rien à défaire.
    com_initialized: bool,
}

impl MediaSession {
    pub fn start() -> windows::core::Result<Self> {
        // SAFETY : initialisation de COM puis de Media Foundation pour le fil appelant ; `Drop` les défait.
        let com_initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let started = unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) };
        let session = Self { com_initialized };
        // En cas d'échec, `session` se défait en sortant : COM est rendu.
        started?;
        Ok(session)
    }
}

impl Drop for MediaSession {
    fn drop(&mut self) {
        // SAFETY : apparié au démarrage fait dans `start`.
        unsafe {
            let _ = MFShutdown();
            if self.com_initialized {
                CoUninitialize();
            }
        }
    }
}
