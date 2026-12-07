// La fenêtre « onboarding » : l'accueil du premier lancement. Son contenu est en React
// (`src/app/onboarding/`) ; ce fichier la crée, la protège de la capture, la montre quand son
// contenu est prêt, et décide de la suite : « Terminer » mémorise l'accueil, allume les effets et
// montre l'icône près de l'horloge ; toute autre fermeture (croix, Alt + F4) ferme Wouzz, sauf si
// l'icône a déjà démarré (page trop lente à s'afficher) : la croix ne ferme alors que l'accueil.
//
// Règle du projet : comme les autres fenêtres de contrôle, elle est protégée AVANT d'être montrée
// (`ControlWindows::open_hidden`) ; l'accueil n'apparaît jamais dans une vidéo.

use std::borrow::Cow;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, Monitor, WindowEvent};

use super::mic_check::MicCheck;
use crate::features::overlay::EffectsState;
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::settings::SettingsService;
use crate::features::settings::domain::onboarding_session::OnboardingSession;
use crate::features::settings::preset_service::PresetService;
use crate::features::tray::{self, StartupStatus};

pub const ONBOARDING_LABEL: &str = "onboarding";

// 544 px de large (34 rem, maquette). Hauteur visée : 600 px, hauteur naturelle du contenu, plafonnée
// à 640 px (40 rem, maquette). Sur un écran plus bas, `fitted_height` la réduit pour qu'elle tienne.
const ONBOARDING_HEIGHT: f64 = 600.0;
const ONBOARDING_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(ONBOARDING_LABEL),
    width: 544.0,
    height: ONBOARDING_HEIGHT,
    anchor: Anchor::Center,
    is_interactive: true,
};
/// Temps laissé à la page de l'accueil pour s'afficher (premier chargement de WebView2 compris) ;
/// passé ce délai sans `onboarding_ready`, l'icône et les effets démarrent sans attendre l'accueil.
const LOAD_TIMEOUT: Duration = Duration::from_secs(10);
/// Marge gardée sous la zone de travail de l'écran (points logiques), pour ne jamais coller au bord.
const SCREEN_MARGIN: f64 = 32.0;

/// Hauteur de l'accueil (points logiques) : la visée, réduite si la zone de travail est plus basse.
fn fitted_height(work_area_height: f64) -> f64 {
    ONBOARDING_HEIGHT.min(work_area_height - SCREEN_MARGIN)
}

/// Hauteur de la zone de travail de l'écran, en points logiques (sans la barre des tâches).
fn work_area_height(monitor: &Monitor) -> f64 {
    f64::from(monitor.work_area().size.height) / monitor.scale_factor()
}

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
            Ok(()) => {
                watch_page_load(app.handle().clone());
                return Ok(());
            }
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
    let spec = WindowSpec {
        height: fitted_height(work_area_height(&monitor)),
        ..ONBOARDING_WINDOW
    };
    let window = app.state::<ControlWindows>().open_hidden(&spec, &monitor)?;
    let handle = app.handle().clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            close_mic_check(&handle);
            quit_unless_finished(&handle);
        }
    });
    Ok(())
}

/// Filet : si la page ne s'affiche jamais, la fenêtre resterait cachée, sans icône, et le verrou
/// d'instance unique empêcherait de relancer. L'attente se fait dans un fil à part (la boucle
/// d'événements de Tauri n'est jamais bloquée) ; la suite repasse par le fil principal.
fn watch_page_load(app: AppHandle) {
    thread::spawn(move || {
        thread::sleep(LOAD_TIMEOUT);
        let handle = app.clone();
        if let Err(error) = app.run_on_main_thread(move || start_without_page(&handle)) {
            eprintln!("accueil : délai de chargement non traité : {error}");
        }
    });
}

/// Accueil jamais affiché à temps : l'icône et les effets démarrent, la fenêtre reste (cachée) : si
/// la page s'affiche enfin, l'accueil suit son cours. `onboarding_done` n'est pas écrit.
fn start_without_page(app: &AppHandle) {
    if app
        .get_webview_window(ONBOARDING_LABEL)
        .is_none_or(|window| window.is_visible().unwrap_or(false))
    {
        return; // fermée (croix, « Terminer ») ou page déjà affichée : rien à rattraper
    }
    eprintln!("accueil : page non affichée à temps, l'icône démarre sans l'accueil");
    start_wouzz_once(app);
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
pub fn onboarding_ready(window: tauri::Window, app: AppHandle) -> Result<(), String> {
    let is_closed = app
        .try_state::<Arc<OnboardingSession>>()
        .is_some_and(|session| !session.can_show_window());
    if !is_onboarding(&window) || is_closed {
        return Ok(());
    }
    window
        .show()
        .and_then(|()| window.set_focus())
        .map_err(|error| format!("affichage de l'accueil : {error}"))
}

/// « Terminer » : mémorise l'accueil, allume les effets du préréglage, montre l'icône (sauf si le
/// délai de chargement l'a déjà fait), ferme la fenêtre. La commande est asynchrone ; `destroy`
/// ne l'attend pas (il envoie seulement le message de fermeture à la boucle d'événements).
#[tauri::command]
pub async fn finish_onboarding(window: tauri::Window, app: AppHandle) {
    if !is_onboarding(&window) {
        return;
    }
    let is_first_finish = app
        .try_state::<Arc<OnboardingSession>>()
        .is_some_and(|session| session.finish());
    if is_first_finish {
        // Un accueil terminé mais non écrit (disque plein) ne bloque pas le créateur : Wouzz
        // démarre, et l'accueil reviendra au prochain lancement.
        if let Some(settings) = app.try_state::<SettingsService>()
            && let Err(error) = settings.mark_onboarding_done()
        {
            eprintln!("accueil : réglages non écrits : {error}");
        }
        start_wouzz_once(&app);
    }
    // Même sur un double clic, la fenêtre se ferme : jamais d'accueil resté ouvert.
    close_window(&window);
}

/// Démarre l'icône et les effets une seule fois, sur le fil principal (menu et icône), sans attendre.
fn start_wouzz_once(app: &AppHandle) {
    let is_first_start = app
        .try_state::<Arc<OnboardingSession>>()
        .is_some_and(|session| session.start_wouzz());
    if !is_first_start {
        return;
    }
    let handle = app.clone();
    if let Err(error) = app.run_on_main_thread(move || start_wouzz(&handle)) {
        eprintln!("accueil : démarrage de l'icône non planifié : {error}");
    }
}

/// Ferme la fenêtre. `destroy` ne fait qu'envoyer un message à la boucle d'événements, sans attendre
/// sa réponse : il n'échoue que si cette boucle est déjà fermée (Wouzz en train de s'arrêter). Dans ce
/// cas seulement, on cache la fenêtre. Le vrai filet contre un accueil resté ouvert est le délai de
/// 3 s de la page (`use-onboarding-commands.ts`), pas ce repli.
fn close_window(window: &tauri::Window) {
    let Err(error) = window.destroy() else {
        return;
    };
    eprintln!("accueil : fenêtre non détruite ({error}), elle est cachée");
    close_mic_check(window.app_handle());
    if let Err(error) = window.hide() {
        eprintln!("accueil : fenêtre non cachée : {error}");
    }
}

/// Allume les effets du préréglage actif et montre l'icône près de l'horloge. Le contenu vient du
/// préréglage actif (« Tutoriel » ou celui du créateur), comme au lancement.
fn start_wouzz(app: &AppHandle) {
    if let (Some(settings), Some(presets), Some(effects)) = (
        app.try_state::<SettingsService>(),
        app.try_state::<PresetService>(),
        app.try_state::<EffectsState>(),
    ) {
        let active = presets.settle_active(&settings);
        effects.set_active(active.has_effects());
    }
    let Some(status) = app.try_state::<StartupStatus>() else {
        return;
    };
    if let Err(error) = tray::start(app, *status) {
        eprintln!("accueil : icône près de l'horloge impossible : {error}");
    }
}

/// La croix de la barre de titre : ferme l'accueil, donc Wouzz tant que l'icône n'a pas démarré
/// (voir `quit_unless_finished`).
#[tauri::command]
pub async fn quit_onboarding(window: tauri::Window) {
    if is_onboarding(&window) {
        close_window(&window);
    }
}

/// L'accueil est fermé (« Terminer », croix, Alt + F4) : le micro de la vérification se ferme avec lui.
fn close_mic_check(app: &AppHandle) {
    if let Some(check) = app.try_state::<MicCheck>() {
        check.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_hd_at_150_percent_keeps_the_target_height() {
        // 1280 × 720 utiles : la zone de travail fait ≈ 680 points, la visée tient.
        assert_eq!(fitted_height(680.0), 600.0);
    }

    #[test]
    fn small_screen_shrinks_the_window_and_keeps_the_margin() {
        // 1366 × 768 à 150 % : ≈ 485 points de zone de travail, marge de 32 points gardée.
        assert_eq!(fitted_height(485.0), 453.0);
    }
}
