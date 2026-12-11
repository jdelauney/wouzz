// Où la fenêtre du prompteur se rouvre : sa position et sa taille gardées d'une ouverture à l'autre, en
// pixels physiques du bureau (comme la bulle caméra). Domaine pur : les zones de travail des écrans sont
// reçues en paramètre. Une position gardée dont la fenêtre n'est plus sur aucun écran (écran débranché,
// résolution changée) est abandonnée : l'appelant recentre. La géométrie du plein écran n'est jamais gardée.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::features::camera::domain::bubble_placement::WorkArea;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WindowGeometry {
    /// Le centre de la fenêtre, en pixels du bureau.
    fn center(self) -> (i64, i64) {
        (
            i64::from(self.x) + i64::from(self.width / 2),
            i64::from(self.y) + i64::from(self.height / 2),
        )
    }

    /// Ramenée dans `area` : taille entre `min` (réduit si la zone est plus petite) et la zone entière,
    /// puis position qui garde toute la fenêtre dans la zone.
    pub fn fitted_to(self, area: WorkArea, min: (u32, u32)) -> Self {
        let width = self.width.clamp(min.0.min(area.width), area.width);
        let height = self.height.clamp(min.1.min(area.height), area.height);
        Self {
            x: clamp_start(self.x, width, area.left, area.width),
            y: clamp_start(self.y, height, area.top, area.height),
            width,
            height,
        }
    }

    /// La géométrie gardée, ramenée dans l'écran qui porte son centre ; `None` si ce centre n'est sur
    /// aucun écran (l'appelant recentre alors la fenêtre à sa taille d'origine).
    pub fn restored(self, areas: &[WorkArea], min: (u32, u32)) -> Option<Self> {
        let center = self.center();
        areas
            .iter()
            .find(|area| contains(**area, center))
            .map(|area| self.fitted_to(*area, min))
    }
}

fn contains(area: WorkArea, (x, y): (i64, i64)) -> bool {
    x >= i64::from(area.left)
        && x < i64::from(area.left) + i64::from(area.width)
        && y >= i64::from(area.top)
        && y < i64::from(area.top) + i64::from(area.height)
}

/// Début de la fenêtre sur un axe, ramené pour que toute la fenêtre reste dans la zone.
fn clamp_start(start: i32, size: u32, area_start: i32, area_size: u32) -> i32 {
    let last = i64::from(area_start) + i64::from(area_size) - i64::from(size);
    i64::from(start).clamp(i64::from(area_start), last) as i32
}

/// Pause sans mouvement après laquelle un déplacement ou un redimensionnement est considéré fini.
pub const GESTURE_QUIET: Duration = Duration::from_millis(500);

/// La dernière géométrie « fenêtrée » vue, et ce qui en a déjà été écrit. Le plein écran ne la remplace
/// jamais (la fermeture en plein écran garde la taille d'avant). Un geste (déplacer, redimensionner) donne
/// une seule écriture, une fois fini ; rien n'est écrit si la place n'a pas changé depuis la dernière écriture.
#[derive(Debug, Default)]
pub struct GeometryTracker {
    last: Option<WindowGeometry>,
    changed_at: Option<Instant>,
    written: Option<WindowGeometry>,
}

impl GeometryTracker {
    /// Une place connue et déjà gardée (reprise à l'ouverture) : rien à réécrire tant qu'elle ne bouge pas.
    pub fn seed(&mut self, geometry: WindowGeometry) {
        self.last = Some(geometry);
        self.written = Some(geometry);
        self.changed_at = None;
    }

    /// Note la place vue à l'instant `now`. Plein écran, taille nulle ou place identique : ignoré.
    pub fn note(&mut self, geometry: WindowGeometry, is_fullscreen: bool, now: Instant) {
        let is_usable = !is_fullscreen && geometry.width > 0 && geometry.height > 0;
        if is_usable && self.last != Some(geometry) {
            self.last = Some(geometry);
            self.changed_at = Some(now);
        }
    }

    pub fn last(&self) -> Option<WindowGeometry> {
        self.last
    }

    /// La place à écrire si elle a changé et que le geste est fini (aucun mouvement depuis `GESTURE_QUIET`).
    /// Elle est alors comptée comme écrite : un seul retour par geste.
    pub fn take_due(&mut self, now: Instant) -> Option<WindowGeometry> {
        let changed_at = self.changed_at?;
        if now.saturating_duration_since(changed_at) < GESTURE_QUIET {
            return None;
        }
        self.take_unwritten()
    }

    /// La place à écrire sans attendre (fermeture, sortie de Wouzz), si elle diffère de la dernière écrite.
    pub fn take_unwritten(&mut self) -> Option<WindowGeometry> {
        let last = self.last.filter(|last| self.written != Some(*last))?;
        self.written = Some(last);
        self.changed_at = None;
        Some(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: WorkArea = WorkArea {
        left: 0,
        top: 0,
        width: 1920,
        height: 1040,
    };
    const MIN: (u32, u32) = (360, 240);

    fn geometry(x: i32, y: i32, width: u32, height: u32) -> WindowGeometry {
        WindowGeometry {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn saved_geometry_on_a_screen_is_kept() {
        let saved = geometry(100, 80, 900, 480);
        assert_eq!(saved.restored(&[SCREEN], MIN), Some(saved));
    }

    #[test]
    fn saved_geometry_of_a_vanished_screen_is_dropped() {
        let on_second_screen = geometry(2500, 100, 900, 480);
        assert_eq!(on_second_screen.restored(&[SCREEN], MIN), None);
    }

    #[test]
    fn saved_geometry_too_big_or_too_far_is_brought_back_inside() {
        let fitted = geometry(-500, -300, 3000, 2000)
            .restored(&[SCREEN], MIN)
            .unwrap();
        assert_eq!(fitted, geometry(0, 0, 1920, 1040));
        let corner = geometry(1400, 700, 900, 480)
            .restored(&[SCREEN], MIN)
            .unwrap();
        assert_eq!(corner, geometry(1020, 560, 900, 480));
    }

    #[test]
    fn saved_geometry_on_a_negative_screen_is_kept() {
        let left = WorkArea {
            left: -1920,
            ..SCREEN
        };
        let saved = geometry(-1500, 100, 900, 480);
        assert_eq!(saved.restored(&[SCREEN, left], MIN), Some(saved));
    }

    #[test]
    fn tiny_saved_size_is_raised_to_the_minimum() {
        let fitted = geometry(10, 10, 5, 5).restored(&[SCREEN], MIN).unwrap();
        assert_eq!((fitted.width, fitted.height), MIN);
    }

    #[test]
    fn full_screen_geometry_is_never_kept() {
        let mut tracker = GeometryTracker::default();
        let now = Instant::now();
        let windowed = geometry(100, 80, 900, 480);
        tracker.note(windowed, false, now);
        tracker.note(geometry(0, 0, 1920, 1080), true, now);
        assert_eq!(tracker.last(), Some(windowed));
    }

    #[test]
    fn a_gesture_gives_one_write_after_the_pause() {
        let mut tracker = GeometryTracker::default();
        let start = Instant::now();
        let step = Duration::from_millis(100);
        for i in 0..10 {
            tracker.note(
                geometry(100 + i, 80, 900, 480),
                false,
                start + step * i as u32,
            );
            assert_eq!(
                tracker.take_due(start + step * i as u32),
                None,
                "geste en cours"
            );
        }
        let last = geometry(109, 80, 900, 480);
        let end = start + step * 9;
        assert_eq!(tracker.take_due(end + Duration::from_millis(499)), None);
        assert_eq!(tracker.take_due(end + GESTURE_QUIET), Some(last));
        assert_eq!(
            tracker.take_due(end + GESTURE_QUIET * 4),
            None,
            "une seule écriture"
        );
    }

    #[test]
    fn nothing_is_written_when_the_place_did_not_change() {
        let mut tracker = GeometryTracker::default();
        let now = Instant::now();
        let place = geometry(100, 80, 900, 480);
        tracker.seed(place);
        tracker.note(place, false, now);
        assert_eq!(tracker.take_due(now + GESTURE_QUIET * 2), None);
        assert_eq!(tracker.take_unwritten(), None);
    }

    #[test]
    fn returning_to_the_written_place_writes_nothing_more() {
        let mut tracker = GeometryTracker::default();
        let now = Instant::now();
        let first = geometry(100, 80, 900, 480);
        tracker.note(first, false, now);
        assert_eq!(tracker.take_due(now + GESTURE_QUIET), Some(first));
        tracker.note(geometry(300, 80, 900, 480), false, now);
        tracker.note(first, false, now);
        assert_eq!(tracker.take_unwritten(), None);
    }

    #[test]
    fn closing_writes_the_pending_place_at_once_and_only_once() {
        let mut tracker = GeometryTracker::default();
        let now = Instant::now();
        let place = geometry(100, 80, 900, 480);
        tracker.note(place, false, now);
        assert_eq!(tracker.take_unwritten(), Some(place));
        assert_eq!(tracker.take_unwritten(), None);
    }

    #[test]
    fn full_screen_is_never_written_even_when_closing() {
        let mut tracker = GeometryTracker::default();
        let now = Instant::now();
        tracker.note(geometry(0, 0, 1920, 1080), true, now);
        assert_eq!(tracker.take_unwritten(), None);
    }
}
