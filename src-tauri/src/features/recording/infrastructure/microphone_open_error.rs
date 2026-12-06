// Ce que dit Windows quand le micro ne s'ouvre pas : le code d'erreur (HRESULT) est traduit en
// `MicrophoneError`, la seule chose que le reste de Wouzz connaît.

use wasapi::WasapiError;

use crate::features::recording::MicrophoneError;

// Codes d'erreur Windows (HRESULT) qui disent pourquoi le micro ne s'ouvre pas.
/// `E_ACCESSDENIED` : les paramètres de confidentialité bloquent le micro.
const HRESULT_ACCESS_DENIED: i32 = 0x8007_0005_u32 as i32;
/// `E_NOTFOUND` : aucun périphérique de capture par défaut.
const HRESULT_NOT_FOUND: i32 = 0x8007_0490_u32 as i32;
/// `AUDCLNT_E_DEVICE_INVALIDATED` : le périphérique vient d'être débranché.
const HRESULT_DEVICE_INVALIDATED: i32 = 0x8889_0004_u32 as i32;

/// Ce que dit le code d'erreur de Windows sur l'échec d'ouverture du micro.
fn classify_hresult(code: i32) -> MicrophoneError {
    match code {
        HRESULT_ACCESS_DENIED => MicrophoneError::AccessDenied,
        HRESULT_NOT_FOUND | HRESULT_DEVICE_INVALIDATED => MicrophoneError::NoDevice,
        _ => MicrophoneError::Open,
    }
}

pub fn classify_open_error(error: &WasapiError) -> MicrophoneError {
    match error {
        WasapiError::DeviceNotFound(_) => MicrophoneError::NoDevice,
        WasapiError::Windows(windows_error) => classify_hresult(windows_error.code().0),
        _ => MicrophoneError::Open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnait_l_acces_refuse_par_windows() {
        assert_eq!(
            classify_hresult(HRESULT_ACCESS_DENIED),
            MicrophoneError::AccessDenied
        );
    }

    #[test]
    fn reconnait_l_absence_de_micro() {
        assert_eq!(
            classify_hresult(HRESULT_NOT_FOUND),
            MicrophoneError::NoDevice
        );
        assert_eq!(
            classify_hresult(HRESULT_DEVICE_INVALIDATED),
            MicrophoneError::NoDevice
        );
    }

    #[test]
    fn un_autre_code_reste_une_ouverture_impossible() {
        assert_eq!(
            classify_hresult(0x8000_4005_u32 as i32),
            MicrophoneError::Open
        );
    }
}
