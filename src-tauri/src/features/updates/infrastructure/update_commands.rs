// Les mises à jour côté application : la vérification au lancement ou à la demande, son résultat
// envoyé aux pages et les commandes. Chaque commande vérifie elle-même la fenêtre qui l'appelle.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use super::github_release::{GithubRelease, release_page_url};
use crate::features::recording::RecordingService;
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::appearance_commands::ensure_allowed;
use crate::features::settings::infrastructure::settings_window::SETTINGS_LABEL;
use crate::features::tray::PANEL_LABEL;
use crate::features::updates::domain::app_version::AppVersion;
use crate::features::updates::domain::update_status::UpdateStatus;
use crate::features::updates::{CheckOrigin, UpdateService};

/// Envoyé aux pages après chaque vérification : la charge est un `UpdateView`.
const EVENT_UPDATE_STATE: &str = "update-state";

/// L'interrupteur reprend alors sa vraie valeur : rien n'est appliqué, contrairement aux réglages d'effets.
const STARTUP_CHOICE_NOT_SAVED: &str = "Ce réglage n'a pas pu être enregistré.";

/// Ce que les pages savent des mises à jour.
#[derive(Clone, Serialize)]
pub struct UpdateView {
    installed: String,
    #[serde(flatten)]
    result: ResultView,
}

#[derive(Clone, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum ResultView {
    Idle,
    Checking,
    UpToDate,
    Available { version: String },
    Failed,
}

impl UpdateView {
    fn new(installed: AppVersion, status: UpdateStatus) -> Self {
        let result = match status {
            UpdateStatus::Idle => ResultView::Idle,
            UpdateStatus::Checking => ResultView::Checking,
            UpdateStatus::UpToDate => ResultView::UpToDate,
            UpdateStatus::Available(version) => ResultView::Available {
                version: version.to_string(),
            },
            UpdateStatus::Failed => ResultView::Failed,
        };
        Self {
            installed: installed.to_string(),
            result,
        }
    }
}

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

/// Pose le service, puis vérifie sur un fil à part, sauf si le créateur l'a coupé : le lancement
/// n'attend pas le réseau. Les réglages doivent déjà être posés.
pub fn check_at_launch(app: &AppHandle) {
    app.manage(UpdateService::new(
        installed_version(app),
        Box::new(GithubRelease::official()),
    ));
    // Coupé : aucune demande ne part ; « Vérifier les mises à jour » marche toujours.
    if !app.state::<SettingsService>().check_updates_at_startup() {
        return;
    }
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("verification-mise-a-jour".to_string())
        .spawn(move || {
            check_and_publish(&handle, CheckOrigin::Launch);
        });
    if let Err(error) = spawned {
        eprintln!("vérification des mises à jour impossible : {error}");
    }
}

/// Attend le réseau. Le panneau et les Réglages reçoivent le résultat, quel que soit le demandeur.
fn check_and_publish(app: &AppHandle, origin: CheckOrigin) -> UpdateView {
    let service = app.state::<UpdateService>();
    let status = service.check(origin);
    let view = UpdateView::new(service.installed_version(), status);
    // Une vérification déjà en cours publiera elle-même son résultat.
    if status != UpdateStatus::Checking {
        // Aucune page ouverte : elle lira l'état à son ouverture.
        let _ = app.emit(EVENT_UPDATE_STATE, view.clone());
    }
    view
}

fn require_window(window: &tauri::Window, allowed: &[&str]) -> Result<(), String> {
    if allowed.contains(&window.label()) {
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
    require_window(&window, &[PANEL_LABEL])?;
    Ok(available_version(&app).map(|version| version.to_string()))
}

/// La version installée et le dernier résultat connu, pour la rubrique « À propos ».
#[tauri::command]
pub fn update_state(window: tauri::Window, app: AppHandle) -> Result<UpdateView, String> {
    require_window(&window, &[SETTINGS_LABEL])?;
    let service = app
        .try_state::<UpdateService>()
        .ok_or("mises à jour indisponibles")?;
    Ok(UpdateView::new(
        service.installed_version(),
        service.status(),
    ))
}

/// « Vérifier les mises à jour ». L'attente du réseau se fait sur un fil réservé aux attentes.
#[tauri::command]
pub async fn check_for_updates(
    window: tauri::Window,
    app: AppHandle,
) -> Result<UpdateView, String> {
    require_window(&window, &[SETTINGS_LABEL])?;
    tauri::async_runtime::spawn_blocking(move || check_and_publish(&app, CheckOrigin::OnDemand))
        .await
        .map_err(|error| {
            eprintln!("vérification des mises à jour interrompue : {error}");
            "La vérification n'a pas pu se faire.".to_string()
        })
}

/// L'interrupteur « Vérifier les mises à jour au lancement ».
#[tauri::command]
pub async fn startup_check_choice(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<bool, String> {
    ensure_allowed(&window, &recording)?;
    Ok(settings.check_updates_at_startup())
}

/// Garde le choix du créateur ; il vaut à partir du prochain lancement.
#[tauri::command]
pub async fn choose_startup_check(
    window: tauri::Window,
    is_enabled: bool,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<(), String> {
    ensure_allowed(&window, &recording)?;
    settings
        .save_check_updates_at_startup(is_enabled)
        .map_err(|error| {
            eprintln!("mises à jour : choix du lancement non gardé : {error}");
            STARTUP_CHOICE_NOT_SAVED.to_string()
        })
}

/// Ouvre la page de la version annoncée dans le navigateur. La page de Wouzz ne donne aucune adresse.
#[tauri::command]
pub async fn open_update_page(window: tauri::Window, app: AppHandle) -> Result<(), String> {
    require_window(&window, &[PANEL_LABEL, SETTINGS_LABEL])?;
    let version = available_version(&app).ok_or("aucune nouvelle version")?;
    app.opener()
        .open_url(release_page_url(version), None::<&str>)
        .map_err(|error| {
            eprintln!("ouverture de la page de téléchargement : {error}");
            "La page de téléchargement n'a pas pu s'ouvrir.".to_string()
        })
}
