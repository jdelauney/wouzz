// Image de l'anneau en mémoire (pixels BGRA à alpha prémultiplié), dessinée en Direct2D une seule
// fois : l'anneau ne change pas d'une image à l'autre, seule sa position change.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, ID2D1DCRenderTarget, ID2D1StrokeStyle};
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::Result;

use super::pixel_surface::PixelSurface;
use super::screen::STANDARD_DPI;
use crate::features::overlay::domain::ring::{Color, Ring};

pub(super) const TRANSPARENT: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

pub struct RingBitmap {
    surface: PixelSurface,
}

impl RingBitmap {
    pub fn render(ring: &Ring) -> Result<Self> {
        let surface = PixelSurface::create(ring.canvas_size())?;
        stroke_ring(&surface.render_target()?, ring)?;
        Ok(Self { surface })
    }

    pub fn device_context(&self) -> HDC {
        self.surface.device_context()
    }
}

/// Dessine le trait de l'anneau et, de chaque côté, son liseré sombre. Le liseré est posé à côté du
/// trait et non dessous : une opacité réduite laisse alors voir la couleur choisie, sans fond sombre.
fn stroke_ring(target: &ID2D1DCRenderTarget, ring: &Ring) -> Result<()> {
    let center = ring.canvas_size() as f32 / 2.0;
    let ellipse = D2D1_ELLIPSE {
        point: Vector2 {
            x: center,
            y: center,
        },
        radiusX: ring.radius,
        radiusY: ring.radius,
    };
    // Rayon du milieu de chaque liseré : au bord extérieur et au bord intérieur du trait.
    let outline_offset = (ring.thickness + ring.outline_width) / 2.0;
    let outer_outline = D2D1_ELLIPSE {
        radiusX: ring.radius + outline_offset,
        radiusY: ring.radius + outline_offset,
        ..ellipse
    };
    let inner_outline = D2D1_ELLIPSE {
        radiusX: ring.radius - outline_offset,
        radiusY: ring.radius - outline_offset,
        ..ellipse
    };
    // SAFETY : la cible est valide ; les pinceaux et l'ellipse vivent jusqu'à la fin du dessin.
    unsafe {
        let outline_brush = target.CreateSolidColorBrush(
            &to_d2d_color_with_opacity(ring.outline_color, ring.opacity),
            None,
        )?;
        let ring_brush = target
            .CreateSolidColorBrush(&to_d2d_color_with_opacity(ring.color, ring.opacity), None)?;
        target.BeginDraw();
        target.Clear(Some(&TRANSPARENT));
        for outline in [&outer_outline, &inner_outline] {
            target.DrawEllipse(
                outline,
                &outline_brush,
                ring.outline_width,
                None::<&ID2D1StrokeStyle>,
            );
        }
        target.DrawEllipse(
            &ellipse,
            &ring_brush,
            ring.thickness,
            None::<&ID2D1StrokeStyle>,
        );
        target.EndDraw(None, None)
    }
}

pub(super) fn to_d2d_color(color: Color) -> D2D1_COLOR_F {
    to_d2d_color_with_opacity(color, 1.0)
}

fn to_d2d_color_with_opacity(color: Color, opacity: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: f32::from(color.red) / 255.0,
        g: f32::from(color.green) / 255.0,
        b: f32::from(color.blue) / 255.0,
        a: opacity,
    }
}

/// Anneau et son image, pour l'échelle d'un écran donné.
pub struct ScaledRing {
    pub dpi: u32,
    pub ring: Ring,
    pub bitmap: RingBitmap,
}

impl ScaledRing {
    pub fn render(base: &Ring, dpi: u32) -> Result<Self> {
        let ring = base.scaled(dpi as f32 / STANDARD_DPI as f32);
        let bitmap = RingBitmap::render(&ring)?;
        Ok(Self { dpi, ring, bitmap })
    }
}
