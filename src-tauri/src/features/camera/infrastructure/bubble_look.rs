// Ce que la page de la bulle caméra doit montrer, décidé par les Réglages : la forme, l'arrondi, l'ombre, le contour et la caméra.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::features::camera::domain::bubble_placement::{keep_margin, shadow_margin};
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_region::Outline;
use crate::features::settings::SettingsService;
use crate::features::settings::domain::camera_appearance::CameraAppearance;

/// Ce que la page de la bulle a besoin de savoir : la forme à dessiner, la marge d'ombre (0 sans ombre,
/// en pixels physiques : la page la convertit selon l'échelle de l'écran), le contour (épaisseur en
/// pixels CSS, 0 sans contour, et couleur `#rrggbb`) et le nom de la caméra voulue (`None` : la caméra
/// par défaut). Tout vient des Réglages, jamais de la page, sauf le plein écran (US-032), qui vient de
/// l'état de la bulle : il est ajouté par `BubbleWindow` quand il vaut `true`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BubbleLook {
    pub shape: BubbleShape,
    pub shadow_margin: i32,
    pub border_width: u16,
    pub border_color: String,
    /// Arrondi des coins du carré, du rectangle et du portrait, de 0 à 100 % (le rond l'ignore).
    pub corner_percent: u16,
    pub camera_name: Option<String>,
    /// La webcam couvre tout l'écran : la page dessine un rectangle plein, sans bordure ni ombre.
    pub is_fullscreen: bool,
    /// « Coller au bord » : décide du placement et du maintien dans l'écran, la page n'en a pas besoin.
    #[serde(skip)]
    pub stick_to_edge: bool,
}

impl BubbleLook {
    /// Ce qui décide de la découpe de la fenêtre : la forme, la marge d'ombre et l'arrondi.
    pub(super) fn outline(&self) -> Outline {
        Outline {
            shape: self.shape,
            margin: self.shadow_margin,
            corner_percent: self.corner_percent,
        }
    }

    /// La marge libre que le maintien dans l'écran garde autour de la bulle : nulle quand elle est collée au bord.
    pub(super) fn keep_margin(&self) -> i32 {
        keep_margin(self.shadow_margin, self.stick_to_edge)
    }
}

/// La forme, l'ombre, le contour et la caméra courants des Réglages (la bulle du « Tutoriel », caméra
/// par défaut, sans Réglages).
pub fn current_look(app: &AppHandle) -> BubbleLook {
    let settings = app.try_state::<SettingsService>();
    let camera = settings
        .as_ref()
        .map_or_else(CameraAppearance::tutorial, |settings| {
            settings.appearance_state().current().camera
        });
    BubbleLook {
        shape: camera.bubble_shape(),
        shadow_margin: shadow_margin(camera.shadow),
        border_width: camera.border_width,
        border_color: camera.border_color.hex(),
        corner_percent: camera.corner_percent,
        camera_name: settings.and_then(|settings| settings.camera_device()),
        is_fullscreen: false,
        stick_to_edge: camera.stick_to_edge,
    }
}
