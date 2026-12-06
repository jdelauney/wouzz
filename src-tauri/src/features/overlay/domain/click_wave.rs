// Onde de clic : l'effet bref qui marque l'endroit d'un clic (`docs/design.md` § 9 et § 10).
// Pur calcul, sans Windows : rayon et opacité selon le temps écoulé, et fin de l'onde.

use std::time::{Duration, Instant};

use super::ring::{Bounds, Color};

/// `--violet-500` : le trait de l'onde du clic gauche.
const LEFT_WAVE_COLOR: Color = Color {
    red: 0xb8,
    green: 0x5d,
    blue: 0xf1,
};
/// `--ambre-500` : le trait de l'onde du clic droit, distincte de la violette du clic gauche.
const RIGHT_WAVE_COLOR: Color = Color {
    red: 0xe8,
    green: 0xa1,
    blue: 0x27,
};
/// Rayon du cercle intérieur de l'onde du clic droit, en part du rayon extérieur.
const INNER_RADIUS_RATIO: f32 = 0.55;
/// `--graphite-950` : le liseré sombre qui garde l'onde lisible sur fond clair.
const OUTLINE_COLOR: Color = Color {
    red: 0x09,
    green: 0x09,
    blue: 0x0b,
};

/// Durée de vie d'une onde : sous la seconde exigée par le design.
const DURATION: Duration = Duration::from_millis(600);
const START_RADIUS: f32 = 6.0;
const END_RADIUS: f32 = 38.0;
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
    x: i32,
    y: i32,
    started_at: Instant,
    /// Échelle de l'écran du clic (1,0 à 100 %), pour garder la même taille apparente.
    scale: f32,
}

impl ClickWave {
    /// Onde née en (`x`, `y`) (pixels physiques de l'écran virtuel) sur un écran de `dpi` ppp.
    pub fn new(kind: ClickKind, x: i32, y: i32, started_at: Instant, dpi: u32) -> Self {
        Self {
            kind,
            x,
            y,
            started_at,
            scale: dpi as f32 / STANDARD_DPI as f32,
        }
    }

    pub fn started_at(&self) -> Instant {
        self.started_at
    }

    /// Allure à l'instant `now`, ou `None` quand l'onde est finie.
    pub fn look_at(&self, now: Instant) -> Option<WaveLook> {
        let elapsed = now.saturating_duration_since(self.started_at);
        if elapsed >= DURATION {
            return None;
        }
        let progress = elapsed.as_secs_f32() / DURATION.as_secs_f32();
        // Sortie en douceur (cubique) : l'onde s'élargit vite puis ralentit en s'effaçant.
        let eased = 1.0 - (1.0 - progress).powi(3);
        let radius = (START_RADIUS + (END_RADIUS - START_RADIUS) * eased) * self.scale;
        let (color, inner_radius) = match self.kind {
            ClickKind::Left => (LEFT_WAVE_COLOR, None),
            ClickKind::Right => (RIGHT_WAVE_COLOR, Some(radius * INNER_RADIUS_RATIO)),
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
        let outer_radius = END_RADIUS + THICKNESS / 2.0 + OUTLINE_WIDTH + CANVAS_MARGIN;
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
