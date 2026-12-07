// Onde de clic : l'effet bref qui marque l'endroit d'un clic (`docs/design.md` § 9 et § 10).
// Pur calcul, sans Windows : rayon et opacité selon le temps écoulé, et fin de l'onde.

use std::time::{Duration, Instant};

use super::ring::{Bounds, Color};
use crate::features::settings::domain::appearance::{ClicksAppearance, PaletteColor};

/// Rayon du cercle intérieur de l'onde du clic droit, en part du rayon extérieur.
const INNER_RADIUS_RATIO: f32 = 0.55;
/// `--graphite-950` : le liseré sombre qui garde l'onde lisible sur fond clair.
const OUTLINE_COLOR: Color = Color {
    red: 0x09,
    green: 0x09,
    blue: 0x0b,
};

const START_RADIUS: f32 = 6.0;
const THICKNESS: f32 = 4.0;
const OUTLINE_WIDTH: f32 = 2.0;
/// Marge transparente autour du trait, pour que le lissage des bords ne soit pas coupé.
const CANVAS_MARGIN: f32 = 2.0;
/// Résolution d'un écran à 100 % d'échelle.
const STANDARD_DPI: u32 = 96;

/// Bouton qui a fait l'onde : la forme et la couleur diffèrent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickKind {
    Left,
    Right,
}

/// Allure de l'onde à un instant donné, en pixels de l'écran où elle se trouve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaveLook {
    pub radius: f32,
    /// Rayon du second cercle (clic droit : double cercle), sinon `None`.
    pub inner_radius: Option<f32>,
    pub thickness: f32,
    pub outline_width: f32,
    /// De 1 (pleine) à 0 (disparue).
    pub opacity: f32,
    pub color: Color,
    pub outline_color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClickWave {
    kind: ClickKind,
    /// Les réglages « Effets de clic » au moment du clic : une onde en cours ne change pas de couleur
    /// ni de taille si la personne règle autre chose.
    appearance: ClicksAppearance,
    x: i32,
    y: i32,
    started_at: Instant,
    /// Échelle de l'écran du clic (1,0 à 100 %), pour garder la même taille apparente.
    scale: f32,
}

impl ClickWave {
    /// Onde née en (`x`, `y`) (pixels physiques de l'écran virtuel) sur un écran de `dpi` ppp,
    /// d'après les réglages `appearance` (taille, durée, couleur du bouton).
    pub fn new(
        kind: ClickKind,
        appearance: ClicksAppearance,
        x: i32,
        y: i32,
        started_at: Instant,
        dpi: u32,
    ) -> Self {
        Self {
            kind,
            appearance,
            x,
            y,
            started_at,
            scale: dpi as f32 / STANDARD_DPI as f32,
        }
    }

    pub fn started_at(&self) -> Instant {
        self.started_at
    }

    /// Durée de vie de l'onde : sous la seconde exigée par le design (800 ms au plus).
    fn duration(&self) -> Duration {
        Duration::from_millis(u64::from(self.appearance.duration_ms))
    }

    /// Rayon de l'onde à son plus grand : la moitié de la taille réglée.
    fn end_radius(&self) -> f32 {
        f32::from(self.appearance.size) / 2.0
    }

    /// Allure à l'instant `now`, ou `None` quand l'onde est finie.
    pub fn look_at(&self, now: Instant) -> Option<WaveLook> {
        let elapsed = now.saturating_duration_since(self.started_at);
        let duration = self.duration();
        if elapsed >= duration {
            return None;
        }
        let progress = elapsed.as_secs_f32() / duration.as_secs_f32();
        // Sortie en douceur (cubique) : l'onde s'élargit vite puis ralentit en s'effaçant.
        let eased = 1.0 - (1.0 - progress).powi(3);
        let radius = (START_RADIUS + (self.end_radius() - START_RADIUS) * eased) * self.scale;
        let (color, inner_radius) = match self.kind {
            ClickKind::Left => (wave_color(self.appearance.left_color), None),
            ClickKind::Right => (
                wave_color(self.appearance.right_color),
                Some(radius * INNER_RADIUS_RATIO),
            ),
        };
        Some(WaveLook {
            radius,
            inner_radius,
            thickness: THICKNESS * self.scale,
            outline_width: OUTLINE_WIDTH * self.scale,
            opacity: 1.0 - progress,
            color,
            outline_color: OUTLINE_COLOR,
        })
    }

    /// Côté du carré qui contient l'onde à son plus grand, liseré et marge compris.
    pub fn canvas_size(&self) -> i32 {
        let outer_radius = self.end_radius() + THICKNESS / 2.0 + OUTLINE_WIDTH + CANVAS_MARGIN;
        (outer_radius * 2.0 * self.scale).ceil() as i32
    }

    /// Carré à placer à l'écran pour que l'onde soit centrée sur l'endroit du clic.
    pub fn bounds(&self) -> Bounds {
        let size = self.canvas_size();
        Bounds {
            left: self.x - size / 2,
            top: self.y - size / 2,
            size,
        }
    }
}

fn wave_color(color: PaletteColor) -> Color {
    let [red, green, blue] = color.rgb();
    Color { red, green, blue }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(appearance: ClicksAppearance, kind: ClickKind) -> (ClickWave, Instant) {
        let start = Instant::now();
        (ClickWave::new(kind, appearance, 100, 100, start, 96), start)
    }

    #[test]
    fn tutorial_appearance_is_the_original_wave() {
        let (left, start) = wave(ClicksAppearance::tutorial(), ClickKind::Left);
        let (right, _) = wave(ClicksAppearance::tutorial(), ClickKind::Right);
        let end = start + Duration::from_millis(599);
        let left_look = left.look_at(end).unwrap();
        assert_eq!(
            (
                left_look.color.red,
                left_look.color.green,
                left_look.color.blue
            ),
            (0xb8, 0x5d, 0xf1)
        );
        let right_color = right.look_at(start).unwrap().color;
        assert_eq!(
            (right_color.red, right_color.green, right_color.blue),
            (0xe8, 0xa1, 0x27)
        );
        assert!(left.look_at(start + Duration::from_millis(600)).is_none());
        assert_eq!(left.canvas_size(), 88, "la surface d'avant les Réglages");
    }

    #[test]
    fn size_duration_and_colors_follow_the_settings() {
        let appearance = ClicksAppearance {
            left_color: PaletteColor::Vert,
            size: 160,
            duration_ms: 200,
            ..ClicksAppearance::tutorial()
        };
        let (wave, start) = wave(appearance, ClickKind::Left);
        assert!(wave.look_at(start + Duration::from_millis(200)).is_none());
        let look = wave.look_at(start + Duration::from_millis(199)).unwrap();
        assert!(look.radius > 70.0 && look.radius <= 80.0);
        assert_eq!(look.color.green, 0xab);
        assert!(wave.canvas_size() > 160);
    }
}
