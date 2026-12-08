// Ce que la page de la bulle caméra doit montrer, décidé par les Réglages : la forme, l'ombre et la caméra.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::features::camera::domain::bubble_placement::shadow_margin;
use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::settings::SettingsService;

/// Ce que la page de la bulle a besoin de savoir : la forme à dessiner, la marge d'ombre (0 sans ombre,
/// en pixels physiques : la page la convertit selon l'échelle de l'écran) et le nom de la caméra voulue
/// (`None` : la caméra par défaut). Tout vient des Réglages, jamais de la page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BubbleLook {
    pub shape: BubbleShape,
    pub shadow_margin: i32,
    pub camera_name: Option<String>,
}

/// La forme, l'ombre et la caméra courantes des Réglages (bulle ronde, sans ombre, caméra par défaut
/// sans Réglages).
pub fn current_look(app: &AppHandle) -> BubbleLook {
    app.try_state::<SettingsService>().map_or(
        BubbleLook {
            shape: BubbleShape::default(),
            shadow_margin: 0,
            camera_name: None,
        },
        |settings| {
            let camera = settings.appearance_state().current().camera;
            BubbleLook {
                shape: camera.shape,
                shadow_margin: shadow_margin(camera.shadow),
                camera_name: settings.camera_device(),
            }
        },
    )
}
