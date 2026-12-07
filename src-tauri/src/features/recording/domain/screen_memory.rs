// Où le créateur travaillait avant d'aller chercher l'icône de Wouzz.
// Depuis le menu de l'icône, le curseur est déjà sur la barre des tâches de l'écran principal :
// l'écran à enregistrer est donc celui où le curseur s'est *posé* en dernier, hors barre des
// tâches et hors menu. Un simple passage (le curseur qui traverse un écran en route vers
// l'icône) ne compte pas : il faut y rester un moment.

use std::time::{Duration, Instant};

/// Temps minimal passé sur un écran pour qu'il soit retenu.
pub const DWELL: Duration = Duration::from_millis(400);

/// Retient le dernier écran où le curseur est resté posé. Ne connaît pas Windows : un écran est
/// une valeur comparable (sa poignée), `None` signifie « le curseur est sur la barre des tâches,
/// un menu ou autre chose qui ne dit rien du travail du créateur ».
pub struct ScreenMemory<T: Copy + PartialEq> {
    candidate: Option<(T, Instant)>,
    settled: Option<T>,
}

impl<T: Copy + PartialEq> ScreenMemory<T> {
    pub fn new() -> Self {
        Self {
            candidate: None,
            settled: None,
        }
    }

    /// Un relevé du curseur : l'écran où il est (`None` si ce relevé ne compte pas), à cet instant.
    pub fn observe(&mut self, screen: Option<T>, now: Instant) {
        let Some(screen) = screen else {
            // Le curseur est parti vers la barre ou un menu : le passage en cours ne compte plus.
            self.candidate = None;
            return;
        };
        match self.candidate {
            Some((current, since)) if current == screen => {
                if now.duration_since(since) >= DWELL {
                    self.settled = Some(screen);
                }
            }
            _ => self.candidate = Some((screen, now)),
        }
    }

    /// Le dernier écran où le curseur s'est posé ; `None` tant qu'il ne s'est posé nulle part.
    pub fn settled(&self) -> Option<T> {
        self.settled
    }
}

impl<T: Copy + PartialEq> Default for ScreenMemory<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: Duration = Duration::from_millis(50);

    /// Le curseur reste `count` relevés sur `screen`, à partir de `start`.
    fn stay(
        memory: &mut ScreenMemory<u8>,
        screen: Option<u8>,
        start: Instant,
        count: u32,
    ) -> Instant {
        let mut now = start;
        for _ in 0..count {
            memory.observe(screen, now);
            now += STEP;
        }
        now
    }

    #[test]
    fn nothing_is_remembered_before_the_cursor_settles() {
        let mut memory = ScreenMemory::new();
        stay(&mut memory, Some(2), Instant::now(), 3);
        assert_eq!(memory.settled(), None);
    }

    #[test]
    fn screen_where_the_cursor_rested_is_remembered() {
        let mut memory = ScreenMemory::new();
        stay(&mut memory, Some(2), Instant::now(), 12);
        assert_eq!(memory.settled(), Some(2));
    }

    #[test]
    fn crossing_another_screen_on_the_way_to_the_icon_does_not_replace_it() {
        let mut memory = ScreenMemory::new();
        let now = stay(&mut memory, Some(2), Instant::now(), 12);
        // Traversée rapide de l'écran principal, puis la barre des tâches.
        let now = stay(&mut memory, Some(1), now, 3);
        stay(&mut memory, None, now, 20);
        assert_eq!(memory.settled(), Some(2));
    }

    #[test]
    fn menu_or_taskbar_time_never_counts() {
        let mut memory = ScreenMemory::new();
        let now = stay(&mut memory, Some(2), Instant::now(), 12);
        stay(&mut memory, None, now, 100);
        assert_eq!(memory.settled(), Some(2));
    }

    #[test]
    fn moving_to_another_screen_and_resting_there_replaces_it() {
        let mut memory = ScreenMemory::new();
        let now = stay(&mut memory, Some(2), Instant::now(), 12);
        stay(&mut memory, Some(1), now, 12);
        assert_eq!(memory.settled(), Some(1));
    }

    #[test]
    fn a_pause_on_the_taskbar_restarts_the_dwell() {
        let mut memory = ScreenMemory::new();
        let now = stay(&mut memory, Some(2), Instant::now(), 12);
        // Trois relevés sur l'écran 1, interrompus par la barre, puis trois autres : jamais posé.
        let now = stay(&mut memory, Some(1), now, 3);
        let now = stay(&mut memory, None, now, 1);
        stay(&mut memory, Some(1), now, 3);
        assert_eq!(memory.settled(), Some(2));
    }
}
