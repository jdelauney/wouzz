// La fenêtre « onboarding » : l'accueil du premier lancement. Son contenu est en React
// (`src/app/onboarding/`) ; ce fichier la crée, la protège de la capture, la montre quand son
// contenu est prêt, et décide de la suite : « Terminer » mémorise l'accueil, allume les effets et
// montre l'icône près de l'horloge ; toute autre fermeture (croix, Alt + F4) ferme Wouzz.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; l'accueil n'apparaît jamais dans une vidéo.

use std::sync::Arc;

use tauri::{AppHandle, Manager, WindowEvent};

use super::mic_check::MicCheck;
use crate::features::overlay::EffectsState;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::settings::SettingsService;
use crate::features::settings::domain::onboarding_session::OnboardingSession;
use crate::features::tray::{self, StartupStatus};

pub const ONBOARDING_LABEL: &str = "onboarding";

// 480 px de large, 440 px de haut au plus (maquette) : tient sur 1366 × 768 à 150 %.
const ONBOARDING_WINDOW: WindowSpec = WindowSpec {
    label: ONBOARDING_LABEL,
    width: 480.0,
    height: 440.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Au lancement : montre l'accueil s'il est à faire, sinon montre l'icône tout de suite. Si
/// l'accueil ne peut pas s'ouvrir (écran introuvable, protection refusée), on ne laisse pas Wouzz
/// sans icône : il démarre comme aux lancements suivants, et l'accueil reviendra au prochain.
pub fn launch(app: &tauri::App, status: StartupStatus) -> tauri::Result<()> {
    app.manage(status);
    app.manage(Arc::new(OnboardingSession::default()));
    app.manage(MicCheck::default());
    let is_needed = app.state::<SettingsService>().is_onboarding_needed();
    if is_needed {
        match open_hidden(app) {
            Ok(()) => return Ok(()),
            Err(reason) => eprintln!("accueil : {reason}"),
        }
    }
    tray::start(app.handle(), status)
}

fn open_hidden(app: &tauri::App) -> Result<(), String> {
    let monitor = app
        .primary_monitor()
        .ok()
        .flatten()
        .ok_or("aucun écran trouvé pour l'accueil")?;
    let window = app
        .state::<ControlWindows>()
        .open_hidden(&ONBOARDING_WINDOW, &monitor)?;
    let handle = app.handle().clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            close_mic_check(&handle);
            quit_unless_finished(&handle);
        }
    });
    Ok(())
}

/// Fermée avant « Terminer » : Wouzz se ferme, sans rien écrire dans les réglages.
fn quit_unless_finished(app: &AppHandle) {
    let closing_quits = app
        .try_state::<Arc<OnboardingSession>>()
        .is_some_and(|session| session.closing_quits_wouzz());
    if closing_quits {
        app.exit(0);
    }
}

/// Seule la fenêtre d'accueil peut commander ; son nom vient de Tauri, jamais de la page.
pub fn is_onboarding(window: &tauri::Window) -> bool {
    window.label() == ONBOARDING_LABEL
}

/// Le contenu est affiché : on montre la fenêtre (elle était cachée et déjà protégée) et on lui
/// donne le focus, pour que le clavier serve tout de suite.
#[tauri::command]
pub fn onboarding_ready(window: tauri::Window) -> Result<(), String> {
    if !is_onboarding(&window) {
        return Ok(());
    }
    window
        .show()
        .and_then(|()| window.set_focus())
        .map_err(|error| format!("affichage de l'accueil : {error}"))
}

/// « Terminer » : mémorise l'accueil, allume les effets du préréglage, montre l'icône, ferme la fenêtre.
#[tauri::command]
pub fn finish_onboarding(window: tauri::Window, app: AppHandle) {
    if !is_onboarding(&window) {
        return;
    }
    let Some(session) = app.try_state::<Arc<OnboardingSession>>() else {
        return;
    };
    if !session.finish() {
        return;
    }
    start_after_onboarding(&app);
    let _ = window.destroy();
}

/// Un accueil terminé mais non écrit (disque plein) ne bloque pas le créateur : Wouzz démarre,
/// et l'accueil reviendra au prochain lancement.
fn start_after_onboarding(app: &AppHandle) {
    if let Some(settings) = app.try_state::<SettingsService>() {
        if let Err(error) = settings.mark_onboarding_done() {
            eprintln!("accueil : réglages non écrits : {error}");
        }
        if let Some(effects) = app.try_state::<EffectsState>() {
            effects.set_active(settings.active_preset().has_effects());
        }
    }
    let Some(status) = app.try_state::<StartupStatus>() else {
        return;
    };
    if let Err(error) = tray::start(app, *status) {
        eprintln!("accueil : icône près de l'horloge impossible : {error}");
    }
}

/// La croix de la barre de titre : ferme l'accueil, donc Wouzz (voir `quit_unless_finished`).
#[tauri::command]
pub fn quit_onboarding(window: tauri::Window) {
    if is_onboarding(&window) {
        let _ = window.destroy();
    }
}

/// L'accueil est fermé (« Terminer », croix, Alt + F4) : le micro de la vérification se ferme avec lui.
fn close_mic_check(app: &AppHandle) {
    if let Some(check) = app.try_state::<MicCheck>() {
        check.stop();
    }
}
