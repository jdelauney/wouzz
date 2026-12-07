// La bulle caméra : le visage du créateur dans un médaillon rond posé sur l'écran, visible dans les
// vidéos. Ce module garde son état (case cochée ou non, fausse à chaque lancement) ; la fenêtre et
// la webcam vivent dans `infrastructure::bubble_window`.
//
// Deux choses décident de la fenêtre : la case du menu (le souhait du créateur) et les effets
// (« Couper les effets » masque la bulle et éteint la webcam, sans décocher la case).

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

/// L'état de la bulle caméra. Géré par Tauri ; le menu de l'icône la coche et la décoche.
#[derive(Clone)]
pub struct CameraBubble {
    window: BubbleWindow,
    effects: EffectsState,
    /// Le message « indisponible » quand la bulle ne peut pas s'ouvrir.
    warning: CameraWarningWindow,
    /// Tenu pendant toute une ouverture ou fermeture : deux clics rapides se suivent, sans
    /// ouvrir deux fenêtres.
    state: Arc<Mutex<BubbleState>>,
}

impl CameraBubble {
    pub fn new(window: BubbleWindow, effects: EffectsState, warning: CameraWarningWindow) -> Self {
        Self {
            window,
            effects,
            warning,
            state: Arc::new(Mutex::new(BubbleState::default())),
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

    /// La case « Bulle caméra » est-elle cochée ? (Elle l'est aussi effets coupés.)
    pub fn is_checked(&self) -> bool {
        self.state().is_checked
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
