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

/// Dessine le liseré sombre puis le trait violet par-dessus.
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
    let outline_stroke = ring.thickness + 2.0 * ring.outline_width;
    // SAFETY : la cible est valide ; les pinceaux et l'ellipse vivent jusqu'à la fin du dessin.
    unsafe {
        let outline_brush =
            target.CreateSolidColorBrush(&to_d2d_color(ring.outline_color), None)?;
        let ring_brush = target.CreateSolidColorBrush(&to_d2d_color(ring.color), None)?;
        target.BeginDraw();
        target.Clear(Some(&TRANSPARENT));
        target.DrawEllipse(
            &ellipse,
            &outline_brush,
            outline_stroke,
            None::<&ID2D1StrokeStyle>,
        );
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
    D2D1_COLOR_F {
        r: f32::from(color.red) / 255.0,
        g: f32::from(color.green) / 255.0,
        b: f32::from(color.blue) / 255.0,
        a: 1.0,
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
