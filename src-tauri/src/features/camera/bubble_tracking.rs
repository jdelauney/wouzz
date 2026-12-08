// Ce que la bulle laisse savoir à l'enregistrement et à la version sous-titrée : sa place du moment
// (`BubbleSpot`, écrite par la fenêtre de la bulle, lue par la capture à chaque image) et les traces
// des vidéos enregistrées (`BubbleTraces`, gardées en mémoire tant que Wouzz tourne). Rien ici ne
// dépend de Tauri.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::domain::bubble_placement::BubblePlace;
use super::domain::bubble_trace::BubbleTrace;

/// La place de la bulle maintenant et sa largeur (pixels physiques du bureau) ; `None` quand elle est
/// fermée. La largeur diffère du diamètre pour un rectangle.
#[derive(Clone, Default)]
pub struct BubbleSpot(Arc<Mutex<Option<(BubblePlace, u32)>>>);

impl BubbleSpot {
    pub fn set(&self, place: Option<BubblePlace>, width: u32) {
        *self.lock() = place.map(|place| (place, width));
    }

    /// La bulle a été glissée : même diamètre, nouveau coin. Sans bulle, ne fait rien.
    pub fn move_to(&self, x: i32, y: i32) {
        if let Some((place, _)) = self.lock().as_mut() {
            place.x = x;
            place.y = y;
        }
    }

    pub fn get(&self) -> Option<(BubblePlace, u32)> {
        *self.lock()
    }

    fn lock(&self) -> MutexGuard<'_, Option<(BubblePlace, u32)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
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
