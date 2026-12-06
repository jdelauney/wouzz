// Surface de dessin partagée par les ondes de clic : l'onde change de rayon et d'opacité à chaque
// image, on la redessine donc en Direct2D dans cette surface, puis chaque fenêtre en recopie l'image.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, ID2D1DCRenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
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

    /// Cercle de rayon `radius` au centre de la surface.
    fn circle(&self, radius: f32) -> D2D1_ELLIPSE {
        let center = self.surface.size() as f32 / 2.0;
        D2D1_ELLIPSE {
            point: Vector2 {
                x: center,
                y: center,
            },
            radiusX: radius,
            radiusY: radius,
        }
    }

    /// Pinceaux du liseré sombre et du trait, à l'opacité de l'onde.
    fn brushes(&self, look: &WaveLook) -> Result<(ID2D1SolidColorBrush, ID2D1SolidColorBrush)> {
        let outline_color = D2D1_COLOR_F {
            a: look.opacity,
            ..to_d2d_color(look.outline_color)
        };
        let wave_color = D2D1_COLOR_F {
            a: look.opacity,
            ..to_d2d_color(look.color)
        };
        // SAFETY : la cible est valide ; les pinceaux rendus vivent tant que l'appelant dessine.
        unsafe {
            Ok((
                self.target.CreateSolidColorBrush(&outline_color, None)?,
                self.target.CreateSolidColorBrush(&wave_color, None)?,
            ))
        }
    }

    /// Trace les cercles de l'onde (extérieur puis intérieur) avec `brush`, d'épaisseur `width`.
    fn stroke_circles(&self, look: &WaveLook, brush: &ID2D1SolidColorBrush, width: f32) {
        for radius in [Some(look.radius), look.inner_radius].into_iter().flatten() {
            // SAFETY : la cible et le pinceau sont valides pendant le dessin ouvert par `draw`.
            unsafe {
                self.target.DrawEllipse(
                    &self.circle(radius),
                    brush,
                    width,
                    None::<&ID2D1StrokeStyle>,
                );
            }
        }
    }

    /// Efface la surface puis dessine l'onde (liseré sombre, trait par-dessus) au centre.
    pub fn draw(&self, look: &WaveLook) -> Result<()> {
        let outline_stroke = look.thickness + 2.0 * look.outline_width;
        let (outline_brush, wave_brush) = self.brushes(look)?;
        // SAFETY : la cible est valide ; le dessin ouvert ici est fermé par `EndDraw` plus bas.
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&TRANSPARENT));
        }
        // Les liserés d'abord, puis les traits : le trait du cercle extérieur ne recouvre pas
        // le liseré du cercle intérieur.
        self.stroke_circles(look, &outline_brush, outline_stroke);
        self.stroke_circles(look, &wave_brush, look.thickness);
        // SAFETY : le dessin commencé par `BeginDraw` ci-dessus se termine ici.
        unsafe { self.target.EndDraw(None, None) }
    }
}
