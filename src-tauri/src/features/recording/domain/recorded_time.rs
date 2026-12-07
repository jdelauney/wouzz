// Le temps enregistré d'une vidéo : la durée écoulée depuis le départ, moins celle des pauses.
// C'est le chrono de la barre et la durée annoncée dans la fenêtre de fin ; il reste figé en pause.
// Règle pure : l'appelant donne l'instant, rien ne lit l'horloge ici.

use std::time::{Duration, Instant};

pub struct RecordedTime {
    started: Instant,
    /// Somme des pauses terminées.
    paused_total: Duration,
    /// Début de la pause en cours.
    paused_since: Option<Instant>,
}

impl RecordedTime {
    pub fn start(now: Instant) -> Self {
        Self {
            started: now,
            paused_total: Duration::ZERO,
            paused_since: None,
        }
    }

    /// Début d'une pause ; sans effet si elle a déjà commencé.
    pub fn pause(&mut self, now: Instant) {
        self.paused_since.get_or_insert(now);
    }

    /// Fin de la pause en cours ; sans effet hors pause.
    pub fn resume(&mut self, now: Instant) {
        if let Some(since) = self.paused_since.take() {
            self.paused_total += now.saturating_duration_since(since);
        }
    }

    /// Durée enregistrée à cet instant : figée à l'instant de la pause tant qu'elle dure.
    pub fn elapsed(&self, now: Instant) -> Duration {
        let end = self.paused_since.unwrap_or(now);
        end.saturating_duration_since(self.started)
            .saturating_sub(self.paused_total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses_are_not_counted_and_the_chrono_stays_frozen() {
        let base = Instant::now();
        let mut time = RecordedTime::start(base);
        time.pause(base + Duration::from_secs(10));
        assert_eq!(
            time.elapsed(base + Duration::from_secs(40)),
            Duration::from_secs(10)
        );
        time.resume(base + Duration::from_secs(40));
        assert_eq!(
            time.elapsed(base + Duration::from_secs(45)),
            Duration::from_secs(15)
        );
    }
}
