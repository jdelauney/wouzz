// Option « Son du PC » : cochée ou non, en mémoire seulement. Jamais écrite sur le disque : à chaque
// lancement de Wouzz elle est décochée (aucun son du PC n'entre dans une vidéo par surprise).
// Le menu de l'icône la change ; l'enregistreur la lit au démarrage de chaque enregistrement.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, Default)]
pub struct SystemSoundOption {
    is_enabled: Arc<AtomicBool>,
}

impl SystemSoundOption {
    pub fn is_enabled(&self) -> bool {
        self.is_enabled.load(Ordering::Relaxed)
    }

    /// Inverse l'option d'un seul geste et renvoie le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.is_enabled.fetch_xor(true, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_unchecked_and_toggles() {
        let option = SystemSoundOption::default();
        assert!(!option.is_enabled());
        assert!(option.toggle());
        assert!(option.is_enabled());
    }
}
