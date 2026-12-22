// Les mises à jour côté application : la vérification au lancement, l'annonce envoyée au panneau et
// les commandes. Chaque commande vérifie elle-même la fenêtre qui l'appelle.

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use super::github_release::{GithubRelease, release_page_url};
use crate::features::tray::PANEL_LABEL;
use crate::features::updates::domain::app_version::AppVersion;
use crate::features::updates::{CheckOrigin, UpdateService};

/// Envoyé au panneau après une vérification : la version disponible, ou rien.
const EVENT_UPDATE_NOTICE: &str = "update-notice";

/// En développement seulement : se faire passer pour une ancienne version, pour voir l'annonce.
/// Jamais lue par l'installeur.
#[cfg(debug_assertions)]
const DEV_VERSION_VARIABLE: &str = "WOUZZ_DEV_INSTALLED_VERSION";

fn installed_version(app: &AppHandle) -> AppVersion {
    #[cfg(debug_assertions)]
    if let Some(version) = std::env::var(DEV_VERSION_VARIABLE)
        .ok()
        .and_then(|text| AppVersion::parse(&text))
    {
        return version;
    }
    let version = &app.package_info().version;
    AppVersion::new(version.major, version.minor, version.patch)
}

/// Pose le service et lance la vérification sur un fil à part : le lancement n'attend pas le réseau.
pub fn check_at_launch(app: &AppHandle) {
    app.manage(UpdateService::new(
        installed_version(app),
        Box::new(GithubRelease::official()),
    ));
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("verification-mise-a-jour".to_string())
        .spawn(move || check_and_publish(&handle, CheckOrigin::Launch));
    if let Err(error) = spawned {
        eprintln!("vérification des mises à jour impossible : {error}");
    }
}

fn check_and_publish(app: &AppHandle, origin: CheckOrigin) {
    let status = app.state::<UpdateService>().check(origin);
    let version = status
        .available_version()
        .map(|version| version.to_string());
    // Panneau pas encore créé : il lira l'état à son ouverture.
    let _ = app.emit_to(PANEL_LABEL, EVENT_UPDATE_NOTICE, version);
}

fn require_panel(window: &tauri::Window) -> Result<(), String> {
    if window.label() == PANEL_LABEL {
        Ok(())
    } else {
        Err("action refusée".to_string())
    }
}

fn available_version(app: &AppHandle) -> Option<AppVersion> {
    app.try_state::<UpdateService>()?
        .status()
        .available_version()
}

/// La version plus récente à annoncer, s'il y en a une.
#[tauri::command]
pub fn available_update(window: tauri::Window, app: AppHandle) -> Result<Option<String>, String> {
    require_panel(&window)?;
    Ok(available_version(&app).map(|version| version.to_string()))
}

/// Ouvre la page de la version annoncée dans le navigateur. La page de Wouzz ne donne aucune adresse.
#[tauri::command]
pub async fn open_update_page(window: tauri::Window, app: AppHandle) -> Result<(), String> {
    require_panel(&window)?;
    let version = available_version(&app).ok_or("aucune nouvelle version")?;
    app.opener()
        .open_url(release_page_url(version), None::<&str>)
        .map_err(|error| {
            eprintln!("ouverture de la page de téléchargement : {error}");
            "La page de téléchargement n'a pas pu s'ouvrir.".to_string()
        })
}
