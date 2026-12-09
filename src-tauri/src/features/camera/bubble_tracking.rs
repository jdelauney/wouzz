// Ce que la bulle laisse savoir à l'enregistrement et à la version sous-titrée : sa place du moment
// (`BubbleSpot`, écrite par la fenêtre de la bulle, lue par la capture à chaque image) et les traces
// des vidéos enregistrées (`BubbleTraces`, gardées en mémoire tant que Wouzz tourne). Rien ici ne
// dépend de Tauri.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::domain::bubble_placement::BubblePlace;
use super::domain::bubble_trace::BubbleTrace;
use super::domain::bubble_zoom::compensated_place;
use crate::features::zoom::domain::visible_area::ZoomView;

/// La place de la bulle maintenant et sa largeur (pixels physiques du bureau) ; `None` quand elle est
/// fermée. La largeur diffère du diamètre pour un rectangle. Pendant le zoom en direct, la fenêtre de la
/// bulle est réduite (voir `domain::bubble_zoom`) : la place gardée ici reste la normale, et `get` rend
/// celle que la capture voit sur le bureau, à recadrer avec la vue du zoom.
#[derive(Clone, Default)]
pub struct BubbleSpot {
    place: Arc<Mutex<Option<(BubblePlace, u32)>>>,
    zoom: Arc<Mutex<Option<ZoomView>>>,
}

impl BubbleSpot {
    pub fn set(&self, place: Option<BubblePlace>, width: u32) {
        *lock(&self.place) = place.map(|place| (place, width));
    }

    /// La bulle a été glissée : même diamètre, nouveau coin. Sans bulle, ne fait rien.
    pub fn move_to(&self, x: i32, y: i32) {
        if let Some((place, _)) = lock(&self.place).as_mut() {
            place.x = x;
            place.y = y;
        }
    }

    /// Ce que le zoom en direct montre maintenant (`None` : écran normal).
    pub fn set_zoom(&self, view: Option<ZoomView>) {
        *lock(&self.zoom) = view;
    }

    /// La place de la bulle sur le bureau, telle que la capture la voit (compensée pendant le zoom).
    pub fn get(&self) -> Option<(BubblePlace, u32)> {
        let (place, width) = (*lock(&self.place))?;
        Some(compensated_place(place, width, *lock(&self.zoom)))
    }
}

fn lock<T>(slot: &Mutex<T>) -> MutexGuard<'_, T> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Les traces des vidéos enregistrées pendant cette session de Wouzz, par fichier tel qu'enregistré.
/// Une vidéo d'une session précédente n'en a pas : ses sous-titres restent en bas.
#[derive(Clone, Default)]
pub struct BubbleTraces(Arc<Mutex<HashMap<PathBuf, BubbleTrace>>>);

impl BubbleTraces {
    pub fn keep(&self, video: PathBuf, trace: BubbleTrace) {
        self.lock().insert(video, trace);
    }

    /// La trace de cette vidéo ; vide (bulle jamais vue) si elle est inconnue.
    pub fn of(&self, video: &Path) -> BubbleTrace {
        self.lock().get(video).cloned().unwrap_or_default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<PathBuf, BubbleTrace>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Les deux ensemble : géré par Tauri, partagé par la bulle, l'enregistreur et la fenêtre de fin.
#[derive(Clone, Default)]
pub struct BubbleTracking {
    pub spot: BubbleSpot,
    pub traces: BubbleTraces,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::zoom::domain::live_zoom::{ScreenRect, ZoomFrame};

    fn zoomed_view() -> ZoomView {
        ZoomView {
            frame: ZoomFrame {
                level: 2.0,
                offset_x: 480,
                offset_y: 270,
            },
            screen: ScreenRect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
        }
    }

    /// La place gardée par la bulle reste la normale : seul `get` (lu par la capture) voit la place réduite,
    /// et la sortie du zoom rend la place normale.
    #[test]
    fn the_kept_place_is_never_the_compensated_one() {
        let spot = BubbleSpot::default();
        let place = BubblePlace {
            x: 1500,
            y: 800,
            diameter: 300,
        };
        spot.set(Some(place), 300);
        spot.set_zoom(Some(zoomed_view()));
        let (seen, width) = spot.get().unwrap();
        assert_eq!(
            (seen.x, seen.y, seen.diameter, width),
            (1230, 670, 150, 150)
        );
        spot.set_zoom(None);
        assert_eq!(spot.get(), Some((place, 300)));
    }
}
