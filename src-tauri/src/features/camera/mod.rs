// La bulle caméra : le visage du créateur dans un médaillon rond posé sur l'écran, visible dans les
// vidéos. Ce module garde son état (active ou non, faux à chaque lancement) ; la fenêtre et la
// webcam vivent dans `infrastructure::bubble_window`.

use std::sync::{Arc, Mutex, PoisonError};

use infrastructure::bubble_window::BubbleWindow;

pub mod domain {
    pub mod bubble_placement;
}

pub mod infrastructure {
    pub mod bubble_commands;
    pub mod bubble_window;
    pub mod debounced_save;
}

/// L'état de la bulle caméra. Géré par Tauri ; le menu de l'icône la coche et la décoche.
#[derive(Clone)]
pub struct CameraBubble {
    window: BubbleWindow,
    /// Tenu pendant toute une ouverture ou fermeture : deux clics rapides se suivent, sans
    /// ouvrir deux fenêtres.
    is_active: Arc<Mutex<bool>>,
}

impl CameraBubble {
    pub fn new(window: BubbleWindow) -> Self {
        Self {
            window,
            is_active: Arc::new(Mutex::new(false)),
        }
    }

    pub fn is_active(&self) -> bool {
        *self
            .is_active
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Active la bulle si elle est éteinte, l'éteint sinon, et rend l'état obtenu. Une bulle qui
    /// n'a pas pu s'ouvrir reste éteinte (la raison technique va au journal). Bloque le temps de
    /// créer la WebView2 : à appeler hors du fil principal.
    pub fn toggle(&self) -> bool {
        let mut is_active = self
            .is_active
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *is_active {
            self.window.close();
            *is_active = false;
        } else {
            match self.window.open() {
                Ok(()) => *is_active = true,
                Err(reason) => eprintln!("bulle caméra : {reason}"),
            }
        }
        *is_active
    }

    /// Un cran de molette sur la bulle. Sans bulle active, ne fait rien.
    pub fn resize(&self, grow: bool) -> Result<(), String> {
        self.window.resize(grow)
    }
}
