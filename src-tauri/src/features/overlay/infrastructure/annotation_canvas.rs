// Surface de dessin des annotations d'un écran : aussi grande que l'écran, redessinée en Direct2D
// seulement quand un trait change (jamais à chaque image). Pendant le maintien de Ctrl + Maj + D,
// le fond n'est pas tout à fait transparent (alpha 1, invisible) : une fenêtre en couches laisse
// passer la souris sur ses pixels totalement transparents, et la fenêtre doit la prendre.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_SOLID, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES, D2D1CreateFactory, ID2D1DCRenderTarget,
    ID2D1Factory, ID2D1PathGeometry, ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::Result;

use super::pixel_surface::PixelSurface;
use super::ring_bitmap::{TRANSPARENT, to_d2d_color};
use crate::features::overlay::domain::annotation::{Annotations, ScreenArea, Stroke, StrokeLook};

/// Alpha de 1/255 : invisible, mais assez pour que la fenêtre reçoive la souris.
const MOUSE_CATCHING_BACKGROUND: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0 / 255.0,
};

pub struct AnnotationCanvas {
    // La cible est déclarée avant la surface : elle est libérée avant le contexte qu'elle utilise.
    target: ID2D1DCRenderTarget,
    factory: ID2D1Factory,
    surface: PixelSurface,
    area: ScreenArea,
}

impl AnnotationCanvas {
    /// Surface transparente de la taille de l'écran `area`.
    pub fn create(area: ScreenArea) -> Result<Self> {
        let surface = PixelSurface::create_rect(area.right - area.left, area.bottom - area.top)?;
        let target = surface.render_target()?;
        // SAFETY : création d'une fabrique Direct2D sans options ni pointeur à garder.
        let factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        Ok(Self {
            target,
            factory,
            surface,
            area,
        })
    }

    pub fn area(&self) -> ScreenArea {
        self.area
    }

    pub fn device_context(&self) -> HDC {
        self.surface.device_context()
    }

    pub fn width(&self) -> i32 {
        self.surface.width()
    }

    pub fn height(&self) -> i32 {
        self.surface.height()
    }

    /// Efface la surface puis dessine les traits de cet écran : tous les liserés d'abord, puis les
    /// traits par-dessus, pour qu'un trait ne recouvre pas le liseré d'un autre.
    pub fn draw(
        &self,
        annotations: &Annotations,
        look: &StrokeLook,
        is_catching_mouse: bool,
    ) -> Result<()> {
        let geometries = annotations
            .drawable_on(self.area)
            .map(|stroke| self.path_of(stroke))
            .collect::<Result<Vec<_>>>()?;
        let style = self.round_style()?;
        // SAFETY : la cible est valide ; les pinceaux rendus vivent tant que l'on dessine.
        let (outline_brush, stroke_brush) = unsafe {
            (
                self.target
                    .CreateSolidColorBrush(&to_d2d_color(look.outline_color), None)?,
                self.target
                    .CreateSolidColorBrush(&to_d2d_color(look.color), None)?,
            )
        };
        let background = if is_catching_mouse {
            &MOUSE_CATCHING_BACKGROUND
        } else {
            &TRANSPARENT
        };
        // SAFETY : la cible est valide ; le dessin ouvert ici est fermé par `EndDraw` plus bas.
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(background));
        }
        let outline_width = look.thickness + 2.0 * look.outline_width;
        self.stroke_all(&geometries, &outline_brush, outline_width, &style);
        self.stroke_all(&geometries, &stroke_brush, look.thickness, &style);
        // SAFETY : le dessin commencé par `BeginDraw` ci-dessus se termine ici.
        unsafe { self.target.EndDraw(None, None) }
    }

    fn stroke_all(
        &self,
        geometries: &[ID2D1PathGeometry],
        brush: &ID2D1SolidColorBrush,
        width: f32,
        style: &ID2D1StrokeStyle,
    ) {
        for geometry in geometries {
            // SAFETY : la cible, la géométrie et le pinceau sont valides pendant le dessin ouvert.
            unsafe { self.target.DrawGeometry(geometry, brush, width, style) };
        }
    }

    /// Bouts et angles arrondis : un trait à main levée n'a pas d'arêtes.
    fn round_style(&self) -> Result<ID2D1StrokeStyle> {
        let properties = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 1.0,
            dashStyle: D2D1_DASH_STYLE_SOLID,
            dashOffset: 0.0,
        };
        // SAFETY : `properties` vit jusqu'au retour de l'appel.
        unsafe { self.factory.CreateStrokeStyle(&properties, None) }
    }

    /// Ligne brisée du trait, en pixels de cet écran.
    fn path_of(&self, stroke: &Stroke) -> Result<ID2D1PathGeometry> {
        let mut points = stroke.points().iter().map(|point| Vector2 {
            x: (point.x - self.area.left) as f32,
            y: (point.y - self.area.top) as f32,
        });
        let first = points.next().unwrap_or_default();
        let rest: Vec<Vector2> = points.collect();
        // SAFETY : la géométrie et son récepteur sont créés ici, le récepteur est fermé avant le retour.
        unsafe {
            let geometry = self.factory.CreatePathGeometry()?;
            let sink = geometry.Open()?;
            sink.BeginFigure(first, D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddLines(&rest);
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            sink.Close()?;
            Ok(geometry)
        }
    }
}
