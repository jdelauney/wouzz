// Icône de Wouzz près de l'horloge et son menu : couper ou réactiver les effets, quitter.
// Le menu ne connaît pas le calque : il ne touche qu'à l'état partagé des effets.

use crate::features::overlay::EffectsState;
use tauri::menu::{Menu, MenuEvent, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Runtime};

const ID_TOGGLE_EFFECTS: &str = "toggle_effects";
const ID_QUIT: &str = "quit";
const LABEL_CUT_EFFECTS: &str = "Couper les effets";
const LABEL_ENABLE_EFFECTS: &str = "Activer les effets";
const LABEL_QUIT: &str = "Quitter Wouzz";
const TOOLTIP: &str = "Wouzz";
const TOOLTIP_OVERLAY_FAILED: &str = "Wouzz – l'anneau n'a pas pu s'afficher. Relancez Wouzz.";
const TOOLTIP_CLICKS_FAILED: &str =
    "Wouzz – les effets de clic n'ont pas pu démarrer. Relancez Wouzz.";
const TOOLTIP_KEYS_FAILED: &str =
    "Wouzz – l'affichage des touches n'a pas pu démarrer. Relancez Wouzz.";

/// Ce qui a pu démarrer : le calque, l'écoute des clics, l'écoute du clavier.
#[derive(Clone, Copy)]
pub struct StartupStatus {
    pub overlay: bool,
    pub clicks: bool,
    pub keys: bool,
}

/// Infobulle selon ce qui a échoué au démarrage ; le calque prime sur les clics, puis sur le clavier.
fn tooltip(status: StartupStatus) -> &'static str {
    if !status.overlay {
        TOOLTIP_OVERLAY_FAILED
    } else if !status.clicks {
        TOOLTIP_CLICKS_FAILED
    } else if !status.keys {
        TOOLTIP_KEYS_FAILED
    } else {
        TOOLTIP
    }
}

/// Libellé de l'entrée qui bascule les effets, selon leur état courant.
fn toggle_label(effects_active: bool) -> &'static str {
    if effects_active {
        LABEL_CUT_EFFECTS
    } else {
        LABEL_ENABLE_EFFECTS
    }
}

/// Crée l'icône près de l'horloge et son menu. L'icône reste vivante tant que l'application tourne.
/// Si le calque ou une écoute n'a pas pu démarrer, l'infobulle le dit au créateur.
pub fn start<R: Runtime>(app: &AppHandle<R>, status: StartupStatus) -> tauri::Result<()> {
    let effects = app.state::<EffectsState>().inner().clone();

    let toggle_item = MenuItem::with_id(
        app,
        ID_TOGGLE_EFFECTS,
        toggle_label(effects.is_active()),
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, ID_QUIT, LABEL_QUIT, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle_item, &quit_item])?;

    let mut builder = TrayIconBuilder::new()
        .tooltip(tooltip(status))
        .menu(&menu)
        .on_menu_event(move |app, event| {
            handle_menu_event(app, &event, &effects, &toggle_item);
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Les événements du menu arrivent l'un après l'autre sur le fil principal : deux choix rapides
/// donnent donc un seul état final, et le libellé est toujours relu depuis cet état.
fn handle_menu_event<R: Runtime>(
    app: &AppHandle<R>,
    event: &MenuEvent,
    effects: &EffectsState,
    toggle_item: &MenuItem<R>,
) {
    match event.id().as_ref() {
        ID_TOGGLE_EFFECTS => {
            let is_active = effects.toggle();
            if let Err(error) = toggle_item.set_text(toggle_label(is_active)) {
                eprintln!("Mise à jour du menu impossible : {error}");
            }
        }
        ID_QUIT => app.exit(0),
        _ => {}
    }
}
