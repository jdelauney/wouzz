// Les cases du panneau de l'icône : effets, frappe, bulle caméra, son du PC, sous-titres.
// Chacune change l'état partagé de sa fonction, puis publie l'instantané : le panneau montre
// toujours l'état réel du cœur (une case qui n'a pas pu changer se recale d'elle-même).

use std::sync::atomic::AtomicBool;

use tauri::{AppHandle, Manager, Runtime};

use super::{MenuControls, panel_state};
use crate::features::camera::CameraBubble;
use crate::features::captions::infrastructure::model_window::{CaptionModelWindow, ModelOrigin};
use crate::features::settings::SettingsService;

/// Coupe ou réactive les effets. La bulle caméra suit aussi : effets coupés, elle disparaît
/// (la webcam s'éteint) ; rétablis, elle revient si la case est cochée.
pub(super) fn toggle_effects<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    controls.effects.toggle();
    run_camera_action(app, controls, CameraBubble::sync_with_effects);
    panel_state::publish(app);
}

/// Active ou coupe « Afficher la frappe » (en mémoire seulement : décochée à chaque lancement).
pub(super) fn toggle_typing<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    controls.typing.toggle();
    panel_state::publish(app);
}

/// Allume ou éteint la bulle caméra.
pub(super) fn toggle_camera_bubble<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    run_camera_action(app, controls, |camera| {
        camera.toggle();
    });
}

/// Créer la WebView2 de la bulle bloque le fil qui la crée : le travail part sur un fil à part,
/// puis le panneau reçoit l'état réel (la case se décoche si la bulle n'a pas pu s'ouvrir).
fn run_camera_action<R: Runtime>(
    app: &AppHandle<R>,
    controls: &MenuControls<R>,
    action: impl FnOnce(&CameraBubble) + Send + 'static,
) {
    let camera = controls.camera.clone();
    let app = app.clone();
    std::thread::spawn(move || {
        action(&camera);
        panel_state::publish(&app);
    });
}

/// La bulle s'est fermée d'elle-même (webcam absente, occupée ou refusée) : la case se décoche.
pub fn refresh_camera_check<R: Runtime>(app: &AppHandle<R>) {
    panel_state::publish(app);
}

/// Coche ou décoche le son du PC : lu au démarrage de l'enregistrement suivant. Pendant un
/// enregistrement, la page le dit (« au prochain enregistrement ») : la vidéo en cours n'est pas touchée.
pub(super) fn toggle_system_sound<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    controls.system_sound.toggle();
    panel_state::publish(app);
}

/// Coche ou décoche « Sous-titres » : lue au démarrage de l'enregistrement suivant, et gardée dans
/// les réglages pour le prochain lancement. Première coche, modèle absent : la case reste décochée
/// et une fenêtre annonce le téléchargement ; elle ne se coche qu'une fois le modèle posé.
pub(super) fn toggle_captions<R: Runtime>(app: &AppHandle<R>, controls: &MenuControls<R>) {
    let model = app.state::<CaptionModelWindow>().inner().clone();
    if controls.captions.is_enabled() || model.is_model_present() {
        let is_enabled = controls.captions.toggle();
        apply_captions(app, is_enabled);
        return;
    }
    apply_captions(app, false);
    // La fenêtre bloque le fil qui l'ouvre (WebView2) : elle s'ouvre sur un fil à part.
    let app = app.clone();
    std::thread::spawn(move || {
        // Pas de fin à abandonner ici : le drapeau reste baissé, rien ne l'abandonne.
        if !model.ask(ModelOrigin::Checkbox, &AtomicBool::new(false)) {
            return;
        }
        if let Some(controls) = app.try_state::<MenuControls<R>>() {
            controls.captions.set(true);
            apply_captions(&app, true);
        }
    });
}

/// Garde l'état de la case dans les réglages, puis le montre au panneau.
fn apply_captions<R: Runtime>(app: &AppHandle<R>, is_enabled: bool) {
    if app
        .state::<SettingsService>()
        .save_captions_enabled(is_enabled)
        .is_err()
    {
        eprintln!("Réglages : la case « Sous-titres » n'a pas pu être gardée");
    }
    panel_state::publish(app);
}
