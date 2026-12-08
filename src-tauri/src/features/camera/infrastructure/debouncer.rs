// Le minuteur qui attend la fin d'un geste : l'action part une seule fois, quand le geste s'arrête. La
// fenêtre de la bulle n'a pas le focus, donc aucun événement ne dit « le glisser est fini » : on le déduit
// d'un silence. Chaque déplacement ou cran de molette appelle `touch` ; l'action part quand plus rien n'est
// arrivé depuis `delay`.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

type Action = Arc<dyn Fn() + Send + Sync>;

struct Pending {
    last_touch: Instant,
    /// Vrai tant qu'un fil attend la fin du geste : un seul fil par geste, pas un par pixel.
    is_waiting: bool,
}

#[derive(Clone)]
pub struct Debouncer {
    delay: Duration,
    action: Action,
    pending: Arc<Mutex<Pending>>,
}

impl Debouncer {
    pub fn new(delay: Duration, action: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            delay,
            action: Arc::new(action),
            pending: Arc::new(Mutex::new(Pending {
                last_touch: Instant::now(),
                is_waiting: false,
            })),
        }
    }

    /// Note qu'il s'est passé quelque chose ; relance l'attente.
    pub fn touch(&self) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending.last_touch = Instant::now();
        if !pending.is_waiting {
            pending.is_waiting = true;
            let this = self.clone();
            std::thread::spawn(move || this.wait_for_silence());
        }
    }

    fn wait_for_silence(&self) {
        loop {
            std::thread::sleep(self.delay);
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            if pending.last_touch.elapsed() >= self.delay {
                pending.is_waiting = false;
                drop(pending);
                (self.action)();
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn a_burst_of_touches_runs_the_action_once_after_the_silence() {
        let count = Arc::new(AtomicU32::new(0));
        let counted = Arc::clone(&count);
        let save = Debouncer::new(Duration::from_millis(40), move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        for _ in 0..20 {
            save.touch();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(count.load(Ordering::SeqCst), 0);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
}
