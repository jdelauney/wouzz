// Option « Afficher aussi la frappe » : cochée ou non, en mémoire seulement. Elle n'est jamais
// écrite sur le disque : à chaque lancement de Wouzz, elle est décochée (aucune frappe n'est
// montrée par surprise). Le menu de l'icône la change, le hook clavier la lit sans verrou.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, Default)]
pub struct TypingOption {
    is_enabled: Arc<AtomicBool>,
}

impl TypingOption {
    pub fn is_enabled(&self) -> bool {
        self.is_enabled.load(Ordering::Relaxed)
    }

    /// Inverse l'option d'un seul geste et renvoie le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.is_enabled.fetch_xor(true, Ordering::Relaxed)
    }
}
