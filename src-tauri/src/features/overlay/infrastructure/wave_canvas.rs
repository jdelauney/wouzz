// Surface de dessin partagée par les ondes de clic : l'onde change de rayon et d'opacité à chaque
// image, on la redessine donc en Direct2D dans cette surface, puis chaque fenêtre en recopie l'image.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, ID2D1DCRenderTarget, ID2D1StrokeStyle};
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::Result;

use super::pixel_surface::PixelSurface;
use super::ring_bitmap::{TRANSPARENT, to_d2d_color};
use crate::features::overlay::domain::click_wave::WaveLook;

pub struct WaveCanvas {
    // La cible est déclarée avant la surface : elle est libérée avant le contexte qu'elle utilise.
    target: ID2D1DCRenderTarget,
    surface: PixelSurface,
}

impl WaveCanvas {
    pub fn create(size: i32) -> Result<Self> {
        let surface = PixelSurface::create(size)?;
        let target = surface.render_target()?;
        Ok(Self { target, surface })
    }

    pub fn size(&self) -> i32 {
        self.surface.size()
    }

    pub fn device_context(&self) -> HDC {
        self.surface.device_context()
    }

    /// Efface la surface puis dessine l'onde (liseré sombre, trait par-dessus) au centre.
    pub fn draw(&self, look: &WaveLook) -> Result<()> {
        let center = self.surface.size() as f32 / 2.0;
        let ellipse = D2D1_ELLIPSE {
            point: Vector2 {
                x: center,
                y: center,
            },
            radiusX: look.radius,
            radiusY: look.radius,
        };
        let outline_stroke = look.thickness + 2.0 * look.outline_width;
        let outline_color = D2D1_COLOR_F {
            a: look.opacity,
            ..to_d2d_color(look.outline_color)
        };
        let wave_color = D2D1_COLOR_F {
            a: look.opacity,
            ..to_d2d_color(look.color)
        };
        // SAFETY : la cible est valide ; les pinceaux et l'ellipse vivent jusqu'à la fin du dessin.
        unsafe {
            let outline_brush = self.target.CreateSolidColorBrush(&outline_color, None)?;
            let wave_brush = self.target.CreateSolidColorBrush(&wave_color, None)?;
            self.target.BeginDraw();
            self.target.Clear(Some(&TRANSPARENT));
            self.target.DrawEllipse(
                &ellipse,
                &outline_brush,
                outline_stroke,
                None::<&ID2D1StrokeStyle>,
            );
            self.target.DrawEllipse(
                &ellipse,
                &wave_brush,
                look.thickness,
                None::<&ID2D1StrokeStyle>,
            );
            self.target.EndDraw(None, None)
        }
    }
}
