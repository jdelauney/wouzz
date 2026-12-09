// La demande d'accès à la caméra de la bulle. WebView2 afficherait sa propre demande « utiliser la
// caméra » dans la bulle de 200 px, donc dans la vidéo : la bulle, et elle seule, l'accepte d'office.
// L'accès réel reste soumis aux paramètres de confidentialité de Windows. Les autres fenêtres gardent
// le comportement par défaut de WebView2, et tout autre type de demande aussi (micro, position…).

use tauri::WebviewWindow;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
    COREWEBVIEW2_PERMISSION_STATE_ALLOW, ICoreWebView2Controller,
};
use webview2_com::PermissionRequestedEventHandler;

/// Règle pure : seule la demande de caméra est acceptée.
fn is_accepted(kind: COREWEBVIEW2_PERMISSION_KIND) -> bool {
    kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA
}

/// Abonne la fenêtre aux demandes d'accès : la caméra est acceptée, le reste n'est pas touché.
fn subscribe(controller: &ICoreWebView2Controller) -> Result<(), String> {
    // SAFETY : appel COM sur le fil principal, avec un contrôleur vivant ; le jeton n'est pas gardé
    // (l'abonnement dure autant que la fenêtre).
    let register = || unsafe {
        let webview = controller.CoreWebView2()?;
        let mut token = 0_i64;
        webview.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                args.PermissionKind(&mut kind)?;
                if is_accepted(kind) {
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
                }
                Ok(())
            })),
            &mut token,
        )
    };
    register().map_err(|error| error.to_string())
}

/// Fait accepter la demande de caméra par cette fenêtre. L'abonnement part sur le fil principal
/// (rien de bloquant) ; son échec, rare, est seulement journalisé : WebView2 montrerait alors sa demande.
pub(super) fn accept_camera_only(window: &WebviewWindow) -> Result<(), String> {
    window
        .with_webview(|webview| {
            if let Err(error) = subscribe(&webview.controller()) {
                eprintln!("bulle caméra : abonnement à la demande d'accès impossible : {error}");
            }
        })
        .map_err(|error| format!("accès à la WebView2 de la bulle caméra : {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ, COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
        COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION,
    };

    #[test]
    fn the_camera_is_accepted() {
        assert!(is_accepted(COREWEBVIEW2_PERMISSION_KIND_CAMERA));
    }

    #[test]
    fn every_other_request_is_left_to_the_default() {
        for kind in [
            COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
            COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
            COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
            COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
            COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION,
        ] {
            assert!(!is_accepted(kind));
        }
    }
}
