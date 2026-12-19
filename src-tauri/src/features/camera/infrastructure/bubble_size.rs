// La taille de la bulle caméra : la molette, la jauge des Réglages, et la taille réelle que la jauge doit montrer.
// Même fenêtre que `bubble_window` (dont ce fichier est la partie « taille »), comme `bubble_shortcuts` l'est
// pour `BubbleFrame`.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::features::camera::domain::bubble_placement::{
    BubblePlace, DEFAULT_DIAMETER, clamp_diameter, resized_around_center, wheel_diameter,
};
use crate::features::camera::infrastructure::bubble_look::current_look;
use crate::features::camera::infrastructure::bubble_window::{BubbleWindow, CAMERA_BUBBLE_LABEL};
use crate::features::camera::infrastructure::debouncer::Debouncer;
use crate::features::settings::SettingsService;
use crate::features::settings::infrastructure::settings_window::SETTINGS_LABEL;

/// Événement reçu par les Réglages après chaque changement de taille de la bulle (charge : la taille réelle, en px).
const EVENT_BUBBLE_SIZE: &str = "bubble-size";

/// La taille réelle de la bulle ouverte, et le moyen d'en prévenir la jauge des Réglages. Chaque chemin qui
/// change la taille (molette, jauge, forme, coin, glisser vers un écran plus petit, ouverture) la note ici :
/// la jauge et la molette montrent ainsi toujours la même taille.
#[derive(Clone)]
pub(super) struct SizeNotice {
    app: AppHandle,
    diameter: Arc<AtomicU32>,
}

impl SizeNotice {
    pub(super) fn new(app: AppHandle) -> Self {
        Self {
            app,
            diameter: Arc::new(AtomicU32::new(DEFAULT_DIAMETER)),
        }
    }

    /// La taille réelle connue (pixels physiques).
    pub(super) fn current(&self) -> u32 {
        self.diameter.load(Ordering::SeqCst)
    }

    /// Retient la taille sans prévenir personne (ouverture : la jauge lit la taille gardée).
    pub(super) fn store(&self, diameter: u32) {
        self.diameter.store(diameter, Ordering::SeqCst);
    }

    /// La taille réelle est celle-ci : retenue, et la jauge prévenue si elle a changé.
    pub(super) fn note(&self, diameter: u32) {
        if self.diameter.swap(diameter, Ordering::SeqCst) != diameter {
            self.emit(diameter);
        }
    }

    /// Prévient la fenêtre des Réglages (sans elle ouverte, l'événement n'a pas de destinataire).
    pub(super) fn emit(&self, diameter: u32) {
        if let Err(error) = self
            .app
            .emit_to(SETTINGS_LABEL, EVENT_BUBBLE_SIZE, diameter)
        {
            eprintln!("taille de la bulle caméra : {error}");
        }
    }
}

/// La taille choisie bulle fermée : gardée en mémoire à chaque cran de la jauge, écrite dans `settings.json`
/// une seule fois, quand la jauge ne bouge plus (comme la place de la bulle ouverte).
#[derive(Clone)]
pub(super) struct ClosedSizeKeeper {
    app: AppHandle,
    wanted: Arc<Mutex<Option<BubblePlace>>>,
    saver: Debouncer,
}

impl ClosedSizeKeeper {
    pub(super) fn new(app: AppHandle, delay: Duration) -> Self {
        let wanted = Arc::new(Mutex::new(None));
        let saver = {
            let (app, wanted) = (app.clone(), Arc::clone(&wanted));
            Debouncer::new(delay, move || write_wanted(&app, &wanted))
        };
        Self { app, wanted, saver }
    }

    fn want(&self, place: BubblePlace) {
        *self.wanted.lock().unwrap_or_else(PoisonError::into_inner) = Some(place);
        self.saver.touch();
    }

    /// La taille voulue, pas encore écrite.
    fn wanted_diameter(&self) -> Option<u32> {
        self.wanted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .map(|place| place.diameter)
    }

    /// Écrit tout de suite ce qui attend (l'ouverture lit les réglages).
    pub(super) fn flush(&self) {
        write_wanted(&self.app, &self.wanted);
    }
}

fn write_wanted(app: &AppHandle, wanted: &Mutex<Option<BubblePlace>>) {
    let Some(place) = wanted.lock().unwrap_or_else(PoisonError::into_inner).take() else {
        return;
    };
    let Some(settings) = app.try_state::<SettingsService>() else {
        eprintln!("taille de la bulle caméra non gardée : réglages indisponibles");
        return;
    };
    if let Err(error) = settings.save_camera_bubble(place) {
        eprintln!("taille de la bulle caméra non gardée : {error}");
    }
}

impl BubbleWindow {
    /// Un cran de molette : la bulle grandit ou rétrécit autour de son centre, entre 120 et
    /// 800 px (ramenée à la plus grande taille qui tient dans l'écran). Sans bulle ouverte, ne fait rien.
    pub fn resize(&self, grow: bool) -> Result<(), String> {
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return Ok(());
        };
        // Plein écran : la molette n'y fait rien.
        if self.frame.is_fullscreen() {
            return Ok(());
        }
        let current = self
            .frame
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        self.resize_open(&window, current, wheel_diameter(current.diameter, grow))
            .map(|_| ())
    }

    /// La taille de la bulle, en px : celle de la bulle ouverte, sinon la taille voulue ou gardée (200 px si
    /// jamais gardée). Lue par la jauge des Réglages.
    pub fn size(&self) -> u32 {
        if self.app.get_webview_window(CAMERA_BUBBLE_LABEL).is_some() {
            return self.size_notice.current();
        }
        self.closed_size.wanted_diameter().unwrap_or_else(|| {
            self.app
                .try_state::<SettingsService>()
                .and_then(|settings| settings.camera_bubble())
                .map_or(DEFAULT_DIAMETER, |place| clamp_diameter(place.diameter))
        })
    }

    /// La jauge des Réglages : la bulle prend cette taille (bornée à 120-800 px, puis ramenée à l'écran)
    /// autour de son centre, et la taille réelle est rendue. Bulle fermée, la taille voulue est gardée et la
    /// bulle s'ouvrira à cette taille. Plein écran : rien ne change. Hors du fil principal.
    pub fn set_size(&self, diameter: u32) -> Result<u32, String> {
        let wanted = clamp_diameter(diameter);
        let Some(window) = self.app.get_webview_window(CAMERA_BUBBLE_LABEL) else {
            return self.keep_size(wanted);
        };
        if self.frame.is_fullscreen() {
            return Ok(self.size_notice.current());
        }
        let current = self
            .frame
            .read_place(&window)
            .ok_or("place de la bulle caméra illisible")?;
        self.resize_open(&window, current, wanted)
    }

    /// Redimensionne la bulle ouverte, ramenée dans l'écran ; garde la place, prévient les Réglages et rend la
    /// taille réelle. Une bulle posée dans un coin y reste (même marge, zone de travail, barre des tâches
    /// épargnée) ; une autre grandit autour de son centre.
    fn resize_open(
        &self,
        window: &WebviewWindow,
        current: BubblePlace,
        wanted: u32,
    ) -> Result<u32, String> {
        if wanted == current.diameter {
            return Ok(current.diameter);
        }
        let look = current_look(&self.app);
        let (outline, shape) = (look.outline(), look.shape);
        let cornered = self
            .frame
            .corner_of_bubble(window, shape, look.stick_to_edge)
            .and_then(|corner| self.frame.corner_place(window, corner, wanted, &look));
        let next = cornered.unwrap_or_else(|| {
            self.frame.fitted(
                resized_around_center(current, shape, wanted),
                shape,
                look.keep_margin(),
            )
        });
        self.frame.shape_and_place(window, next, outline)?;
        self.spot.set(Some(next), shape.width_for(next.diameter));
        self.saver.touch();
        self.size_notice.note(next.diameter);
        Ok(next.diameter)
    }

    /// Bulle fermée : la taille voulue est gardée en mémoire avec la place d'ouverture (celle gardée, sinon
    /// celle par défaut), puis écrite quand la jauge s'arrête.
    fn keep_size(&self, wanted: u32) -> Result<u32, String> {
        let shape = current_look(&self.app).outline().shape;
        self.closed_size.want(BubblePlace {
            diameter: wanted,
            ..self.starting_place(shape)?
        });
        Ok(wanted)
    }
}
