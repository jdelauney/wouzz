// Surveillance de la capture d'un enregistrement : si elle s'arrête seule (écran débranché,
// écriture refusée), le créateur ne doit pas continuer à voir « REC » compter dans le vide.
// Un fil à part interroge la capture ; il ne tient pas le verrou de la session entre deux mesures.
// Le même sondage sert à la surveillance du micro (« la voix a-t-elle disparu ? »).

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

/// La surveillance en cours. Abandonner cette valeur l'arrête (le fil se réveille aussitôt).
pub struct CaptureWatch {
    _cancel: Sender<()>,
}

impl CaptureWatch {
    /// Appelle `has_ended` à chaque `interval` ; au premier « oui », lance `on_ended` (qui arrête
    /// l'enregistrement) puis s'éteint.
    pub fn start(
        interval: Duration,
        has_ended: impl Fn() -> bool + Send + 'static,
        on_ended: impl FnOnce() + Send + 'static,
    ) -> Self {
        let (cancel, cancelled) = mpsc::channel::<()>();
        thread::spawn(move || {
            // Rien n'est jamais envoyé sur ce canal : seule la fermeture de l'émetteur réveille l'attente.
            while cancelled.recv_timeout(interval) == Err(RecvTimeoutError::Timeout) {
                if has_ended() {
                    on_ended();
                    return;
                }
            }
        });
        Self { _cancel: cancel }
    }
}
