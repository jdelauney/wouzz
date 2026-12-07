// La bulle caméra : le visage du créateur dans un médaillon rond posé sur l'écran, visible dans les
// vidéos. Ce module garde son état (case cochée ou non, fausse à chaque lancement) ; la fenêtre et
// la webcam vivent dans `infrastructure::bubble_window`.
//
// Deux choses décident de la fenêtre : la case du menu (le souhait du créateur) et les effets
// (« Couper les effets » masque la bulle et éteint la webcam, sans décocher la case).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::features::overlay::EffectsState;
use domain::bubble_rules::is_bubble_shown;
use domain::camera_problem::CameraProblem;
use infrastructure::bubble_window::BubbleWindow;
use infrastructure::camera_warning_window::CameraWarningWindow;

pub mod bubble_tracking;

pub mod domain {
    pub mod bubble_placement;
    pub mod bubble_rules;
    pub mod bubble_trace;
    pub mod camera_problem;
}

pub mod infrastructure {
    pub mod bubble_commands;
    pub mod bubble_window;
    pub mod camera_warning_window;
    pub mod debounced_save;
}

/// Ce que le créateur veut (la case) et ce qui existe (la fenêtre).
#[derive(Default)]
struct BubbleState {
    is_checked: bool,
    is_open: bool,
}

/// Ce que le fil principal (le panneau) lit sans attendre le verrou de l'état : la case, et s'il
/// y a une action en cours. `CameraBubble` tient la case à jour ; `BusyGuard` tient les actions.
#[derive(Default)]
struct BubbleFlags {
    checked: AtomicBool,
    pending: AtomicUsize,
}

impl BubbleFlags {
    fn is_checked(&self) -> bool {
        self.checked.load(Ordering::Acquire)
    }

    fn is_busy(&self) -> bool {
        self.pending.load(Ordering::Acquire) > 0
    }

    fn begin_action(flags: &Arc<Self>) -> BusyGuard {
        flags.pending.fetch_add(1, Ordering::AcqRel);
        BusyGuard(Arc::clone(flags))
    }
}

/// Une action de la bulle en cours : la marque « occupée » tombe quand ce garde est lâché, même si
/// l'action échoue (sinon la case resterait désactivée).
pub struct BusyGuard(Arc<BubbleFlags>);

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.pending.fetch_sub(1, Ordering::AcqRel);
    }
}

/// L'état de la bulle caméra. Géré par Tauri ; le menu de l'icône la coche et la décoche.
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

    /// La case « Bulle caméra » est-elle cochée ? (Elle l'est aussi effets coupés.) Lu sans le
    /// verrou : le panneau le lit sur le fil principal, qui ne doit pas attendre une ouverture.
    pub fn is_checked(&self) -> bool {
        self.flags.is_checked()
    }

    /// Une ouverture ou une fermeture est-elle en cours ? Lu sans le verrou, comme `is_checked`.
    pub fn is_busy(&self) -> bool {
        self.flags.is_busy()
    }

    /// Marque le début d'une action, à poser sur le fil principal avant de la lancer sur un fil à
    /// part. La marque tombe quand le garde rendu est lâché.
    pub fn begin_action(&self) -> BusyGuard {
        BubbleFlags::begin_action(&self.flags)
    }

    /// Coche la case si elle est décochée, la décoche sinon, et rend la case obtenue. Une bulle
    /// qui n'a pas pu s'ouvrir décoche la case et montre le message « indisponible » (la raison
    /// technique va au journal). Bloque le temps de créer la WebView2 : à appeler hors du fil principal.
    pub fn toggle(&self) -> bool {
        let mut state = self.state();
        state.is_checked = !state.is_checked;
        self.apply(&mut state);
        state.is_checked
    }

    /// Met la fenêtre en accord avec la case et les effets : à appeler après un changement des
    /// effets. Hors du fil principal, comme `toggle`.
    pub fn sync_with_effects(&self) {
        let mut state = self.state();
        self.apply(&mut state);
    }

    /// La webcam n'a pas pu s'allumer ou s'est éteinte : la bulle se ferme et la case se décoche.
    /// Rend `false` si la case était déjà décochée (rapport tardif d'une bulle déjà fermée : rien
    /// à dire au créateur).
    pub fn give_up(&self) -> bool {
        let mut state = self.state();
        if !state.is_checked {
            return false;
        }
        state.is_checked = false;
        self.apply(&mut state);
        true
    }

    fn apply(&self, state: &mut BubbleState) {
        self.flags
            .checked
            .store(state.is_checked, Ordering::Release);
        let wanted = is_bubble_shown(state.is_checked, self.effects.is_active());
        if wanted == state.is_open {
            return;
        }
        if wanted {
            match self.window.open() {
                Ok(()) => state.is_open = true,
                Err(reason) => {
                    eprintln!("bulle caméra : {reason}");
                    state.is_checked = false;
                    self.flags.checked.store(false, Ordering::Release);
                    // Le créateur doit savoir pourquoi la case se décoche, sans bloquer le fil principal.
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

    /// Un cran de molette sur la bulle. Sans bulle active, ne fait rien.
    pub fn resize(&self, grow: bool) -> Result<(), String> {
        self.window.resize(grow)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::*;

    /// Le panneau lit la case et « occupée » sur le fil principal : une ouverture qui tient le verrou
    /// de l'état ne doit pas le faire attendre. (La liaison avec `CameraBubble` ne se teste pas sans
    /// WebView : elle se vérifie à la lecture de `is_checked` et `is_busy`.)
    #[test]
    fn reading_the_flags_does_not_wait_for_the_opening_lock() {
        let state = Arc::new(Mutex::new(BubbleState::default()));
        let flags = Arc::new(BubbleFlags::default());
        flags.checked.store(true, Ordering::Release);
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
        thread::spawn(move || {
            read_tx
                .send((reader.is_checked(), reader.is_busy()))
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
