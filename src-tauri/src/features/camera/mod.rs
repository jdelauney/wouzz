// La bulle caméra : le visage du créateur dans un médaillon (rond, carré ou rectangle) posé sur l'écran, visible dans les
// vidéos. Ce module garde son état (interrupteur « Bulle caméra » allumé ou non, coupé à chaque lancement) ; la fenêtre et
// la webcam vivent dans `infrastructure::bubble_window`.
//
// Deux choses décident de la fenêtre : l'interrupteur « Bulle caméra » du panneau (le souhait du
// créateur, gardé dans `EffectsState`) et le général (« Couper les effets » masque la bulle et éteint
// la webcam, sans toucher à l'interrupteur). La bulle est montrée quand les deux sont actifs.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use crate::features::overlay::{Effect, EffectsState};
use crate::features::zoom::domain::visible_area::ZoomView;
use domain::bubble_corner::BubbleCorner;
use domain::bubble_rules::{accepts_bubble_shortcut, is_bubble_shown};
use domain::camera_problem::CameraProblem;
use infrastructure::bubble_look::BubbleLook;
use infrastructure::bubble_window::BubbleWindow;
use infrastructure::camera_warning_window::CameraWarningWindow;

pub mod bubble_tracking;

pub mod domain {
    pub mod bubble_corner;
    pub mod bubble_fullscreen;
    pub mod bubble_placement;
    pub mod bubble_rules;
    pub mod bubble_shape;
    pub mod bubble_trace;
    pub mod bubble_zoom;
    pub mod camera_problem;
}

pub mod infrastructure {
    mod bubble_builder;
    mod bubble_caption;
    pub mod bubble_commands;
    pub mod bubble_frame;
    pub mod bubble_look;
    pub mod bubble_region;
    mod bubble_save;
    mod bubble_shortcuts;
    mod bubble_size;
    pub mod bubble_window;
    mod bubble_zoom;
    pub mod camera_list;
    mod camera_permission;
    pub mod camera_warning_window;
    pub mod debouncer;
}

/// Ce qui existe : la fenêtre. Ce que le créateur veut est l'interrupteur de `EffectsState`.
#[derive(Default)]
struct BubbleState {
    is_open: bool,
}

/// Ce que le fil principal (le panneau) lit sans attendre le verrou de l'état : s'il y a une action
/// en cours. `BusyGuard` tient les actions. (L'interrupteur, atomique, se lit dans `EffectsState`.)
#[derive(Default)]
struct BubbleFlags {
    pending: AtomicUsize,
}

impl BubbleFlags {
    fn is_busy(&self) -> bool {
        self.pending.load(Ordering::Acquire) > 0
    }

    fn begin_action(flags: &Arc<Self>) -> BusyGuard {
        flags.pending.fetch_add(1, Ordering::AcqRel);
        BusyGuard(Arc::clone(flags))
    }
}

/// Une action de la bulle en cours : la marque « occupée » tombe quand ce garde est lâché, même si
/// l'action échoue (sinon l'interrupteur resterait désactivé).
pub struct BusyGuard(Arc<BubbleFlags>);

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.pending.fetch_sub(1, Ordering::AcqRel);
    }
}

/// L'état de la bulle caméra. Géré par Tauri ; le menu de l'icône l'allume et l'éteint.
#[derive(Clone)]
pub struct CameraBubble {
    window: BubbleWindow,
    effects: EffectsState,
    /// Le message « indisponible » quand la bulle ne peut pas s'ouvrir.
    warning: CameraWarningWindow,
    /// Tenu pendant toute une ouverture ou fermeture : deux clics rapides se suivent, sans
    /// ouvrir deux fenêtres. Jamais lu sur le fil principal.
    state: Arc<Mutex<BubbleState>>,
    flags: Arc<BubbleFlags>,
}

impl CameraBubble {
    pub fn new(window: BubbleWindow, effects: EffectsState, warning: CameraWarningWindow) -> Self {
        Self {
            window,
            effects,
            warning,
            state: Arc::new(Mutex::new(BubbleState::default())),
            flags: Arc::new(BubbleFlags::default()),
        }
    }

    /// Ferme la bulle en gardant sa place, avant de quitter. Sans le verrou de l'état : une ouverture
    /// en cours peut attendre le fil principal, qui est celui d'ici.
    pub fn close(&self) {
        self.window.close();
    }

    fn state(&self) -> MutexGuard<'_, BubbleState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// L'interrupteur « Bulle caméra » est-il actif ? (Il l'est aussi effets coupés.) Atomique, sans le
    /// verrou : le panneau le lit sur le fil principal, qui ne doit pas attendre une ouverture.
    pub fn is_switch_on(&self) -> bool {
        self.effects.is_switch_on(Effect::Camera)
    }

    /// Une ouverture ou une fermeture est-elle en cours ? Lu sans le verrou, comme `is_switch_on`.
    pub fn is_busy(&self) -> bool {
        self.flags.is_busy()
    }

    /// Marque le début d'une action, à poser sur le fil principal avant de la lancer sur un fil à
    /// part. La marque tombe quand le garde rendu est lâché.
    pub fn begin_action(&self) -> BusyGuard {
        BubbleFlags::begin_action(&self.flags)
    }

    /// Inverse l'interrupteur « Bulle caméra » : atomique, sans attente, donc possible sur le fil
    /// principal. La fenêtre suit par `sync_with_effects`, hors du fil principal.
    pub fn toggle_switch(&self) {
        self.effects.toggle_switch(Effect::Camera);
    }

    /// Met la fenêtre en accord avec l'interrupteur et le général : à appeler après un changement de
    /// l'un d'eux. Une bulle qui n'a pas pu s'ouvrir remet l'interrupteur sur coupé et montre le
    /// message « indisponible » (la raison technique va au journal). Bloque le temps de créer la
    /// WebView2 : à appeler hors du fil principal.
    pub fn sync_with_effects(&self) {
        let mut state = self.state();
        self.apply(&mut state);
    }

    /// La webcam n'a pas pu s'allumer ou s'est éteinte : la bulle se ferme et l'interrupteur « Bulle
    /// caméra » revient sur coupé. Rend `false` s'il était déjà coupé (rapport tardif d'une bulle déjà
    /// fermée : rien à dire au créateur).
    pub fn give_up(&self) -> bool {
        let mut state = self.state();
        if !self.is_switch_on() {
            return false;
        }
        self.effects.set_switch(Effect::Camera, false);
        self.apply(&mut state);
        true
    }

    fn apply(&self, state: &mut BubbleState) {
        let wanted = is_bubble_shown(self.is_switch_on(), self.effects.is_active());
        if wanted == state.is_open {
            return;
        }
        if wanted {
            match self.window.open() {
                Ok(()) => state.is_open = true,
                Err(reason) => {
                    eprintln!("bulle caméra : {reason}");
                    self.effects.set_switch(Effect::Camera, false);
                    // Le créateur doit savoir pourquoi l'interrupteur revient sur coupé, sans bloquer le fil principal.
                    if let Err(reason) = self.warning.show(CameraProblem::Unavailable) {
                        eprintln!("message de la caméra : {reason}");
                    }
                }
            }
        } else {
            self.window.close();
            state.is_open = false;
        }
    }

    /// La forme ou la caméra a changé dans les Réglages : la bulle ouverte suit (voir `BubbleWindow::apply_look`).
    pub fn apply_look(&self) -> Result<(), String> {
        self.window.apply_look()
    }

    /// Le contour a changé dans les Réglages : la page de la bulle se redessine, sans bouger la fenêtre.
    pub fn refresh_look(&self) -> Result<(), String> {
        self.window.refresh_look()
    }

    /// L'arrondi des coins a changé dans les Réglages : la découpe de la fenêtre est refaite à sa place, et la page prévenue.
    pub fn refresh_corners(&self) -> Result<(), String> {
        self.window.refresh_corners()
    }

    /// Ce que la page de la bulle montre maintenant : la forme, l'ombre, la caméra et le plein écran réel.
    pub fn look(&self) -> BubbleLook {
        self.window.look()
    }

    /// Un raccourci de coin (US-032). Bulle masquée (interrupteur coupé ou effets coupés) ou en cours
    /// d'ouverture ou de fermeture : rien. Lu sans le verrou de l'état (`is_busy`, atomique) : une ouverture
    /// qui tient le verrou ne fait pas attendre le fil du raccourci. Hors du fil principal.
    pub fn place_in_corner(&self, corner: BubbleCorner) -> Result<(), String> {
        let is_shown = is_bubble_shown(self.is_switch_on(), self.effects.is_active());
        if !accepts_bubble_shortcut(is_shown, self.is_busy()) {
            return Ok(());
        }
        self.window.place_in_corner(corner)
    }

    /// Le raccourci du plein écran (US-032) : mêmes règles qu'un coin (bulle masquée ou en cours d'ouverture ou
    /// de fermeture : rien). Déjà en plein écran, la fenêtre ne fait rien non plus. Hors du fil principal.
    pub fn fullscreen(&self) -> Result<(), String> {
        let is_shown = is_bubble_shown(self.is_switch_on(), self.effects.is_active());
        if !accepts_bubble_shortcut(is_shown, self.is_busy()) {
            return Ok(());
        }
        self.window.fullscreen()
    }

    /// Fait suivre le zoom en direct à la bulle, sur un fil à part (poser la fenêtre attend le fil principal,
    /// que le fil du zoom ne doit pas attendre) : à chaque nouvelle vue, la fenêtre est réduite et déplacée pour
    /// garder à l'écran sa taille et sa place normales. Seule la dernière vue reçue compte.
    pub fn follow_zoom(&self, views: Receiver<Option<ZoomView>>) {
        let window = self.window.clone();
        let spawned = thread::Builder::new()
            .name("bubble-zoom".to_string())
            .spawn(move || {
                while let Ok(mut view) = views.recv() {
                    while let Ok(newer) = views.try_recv() {
                        view = newer;
                    }
                    window.follow_zoom(view);
                }
            });
        if let Err(reason) = spawned {
            eprintln!("bulle caméra : le suivi du zoom n'a pas démarré : {reason}");
        }
    }

    /// Un cran de molette sur la bulle. Sans bulle active, ne fait rien.
    pub fn resize(&self, grow: bool) -> Result<(), String> {
        self.window.resize(grow)
    }

    /// La taille de la bulle pour la jauge des Réglages (ouverte ou gardée).
    pub fn size(&self) -> u32 {
        self.window.size()
    }

    /// La jauge des Réglages : la taille réelle obtenue (voir `BubbleWindow::set_size`).
    pub fn set_size(&self, diameter: u32) -> Result<u32, String> {
        self.window.set_size(diameter)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::*;

    /// Le panneau lit l'interrupteur et « occupée » sur le fil principal : une ouverture qui tient le
    /// verrou de l'état ne doit pas le faire attendre. (La liaison avec `CameraBubble` ne se teste pas
    /// sans WebView : elle se vérifie à la lecture de `is_switch_on` et `is_busy`.)
    #[test]
    fn reading_the_flags_does_not_wait_for_the_opening_lock() {
        let state = Arc::new(Mutex::new(BubbleState::default()));
        let flags = Arc::new(BubbleFlags::default());
        let effects = EffectsState::with_active(true);
        let (held_tx, held_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let holder = Arc::clone(&state);
        let opening = thread::spawn(move || {
            let _state = holder.lock().unwrap();
            held_tx.send(()).unwrap();
            release_rx.recv().unwrap();
        });
        held_rx.recv().unwrap();
        let (read_tx, read_rx) = mpsc::channel();
        let reader = Arc::clone(&flags);
        let switches = effects.clone();
        thread::spawn(move || {
            read_tx
                .send((switches.is_switch_on(Effect::Camera), reader.is_busy()))
                .unwrap();
        });
        let read = read_rx.recv_timeout(Duration::from_secs(2));
        release_tx.send(()).unwrap();
        opening.join().unwrap();
        assert_eq!(read, Ok((true, false)));
    }

    /// La marque « occupée » tient tant qu'une action est en cours, et tombe à la fin de la dernière.
    #[test]
    fn busy_lasts_until_every_action_is_done() {
        let flags = Arc::new(BubbleFlags::default());
        let first = BubbleFlags::begin_action(&flags);
        let second = BubbleFlags::begin_action(&flags);
        assert!(flags.is_busy());
        drop(first);
        assert!(flags.is_busy());
        drop(second);
        assert!(!flags.is_busy());
    }
}
