// Surface de dessin des annotations d'un écran : aussi grande que l'écran, redessinée en Direct2D
// seulement quand un trait change (jamais à chaque image). Pendant le maintien de Ctrl + Maj + D,
// le fond n'est pas tout à fait transparent (alpha 1, invisible) : une fenêtre en couches laisse
// passer la souris sur ses pixels totalement transparents, et la fenêtre doit la prendre.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_SOLID, D2D1_LINE_JOIN_ROUND,
    D2D1_STROKE_STYLE_PROPERTIES, ID2D1DCRenderTarget, ID2D1Factory, ID2D1PathGeometry,
    ID2D1SolidColorBrush, ID2D1StrokeStyle,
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
    // Déclaré dans l'ordre de libération : pinceaux, puis cible, puis le contexte qu'elle utilise.
    brushes: Brushes,
    target: ID2D1DCRenderTarget,
    // La fabrique de la cible : géométries et style doivent venir d'elle (sinon Direct2D refuse
    // le dessin avec `D2DERR_WRONG_FACTORY`).
    factory: ID2D1Factory,
    style: ID2D1StrokeStyle,
    surface: PixelSurface,
    area: ScreenArea,
}

/// Les deux pinceaux, créés une seule fois : le liseré sombre et le trait.
struct Brushes {
    outline: ID2D1SolidColorBrush,
    stroke: ID2D1SolidColorBrush,
}

impl AnnotationCanvas {
    /// Surface transparente de la taille de l'écran `area`.
    pub fn create(area: ScreenArea) -> Result<Self> {
        let surface = PixelSurface::create_rect(area.right - area.left, area.bottom - area.top)?;
        let target = surface.render_target()?;
        // SAFETY : la cible vient d'être créée ; sa fabrique reste valide tant qu'on la garde.
        let factory = unsafe { target.GetFactory()? };
        let style = round_style(&factory)?;
        // Les pinceaux ne dépendent pas de l'échelle de l'écran ; la couleur du trait est posée à chaque trait.
        let colors = StrokeLook::scaled(1.0);
        let brushes = Brushes::create(&target, &colors)?;
        Ok(Self {
            brushes,
            target,
            factory,
            style,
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
            .map(|stroke| Ok((self.path_of(stroke)?, stroke.pen())))
            .collect::<Result<Vec<_>>>()?;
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
        for (geometry, pen) in &geometries {
            let outline_width = look.thickness(pen) + 2.0 * look.outline_width;
            self.stroke(geometry, &self.brushes.outline, outline_width);
        }
        for (geometry, pen) in &geometries {
            // Un seul pinceau : sa couleur est posée juste avant chaque trait, selon son crayon.
            // SAFETY : le pinceau est valide ; la couleur vit jusqu'au retour de l'appel.
            unsafe { self.brushes.stroke.SetColor(&to_d2d_color(pen.color)) };
            self.stroke(geometry, &self.brushes.stroke, look.thickness(pen));
        }
        // SAFETY : le dessin commencé par `BeginDraw` ci-dessus se termine ici.
        unsafe { self.target.EndDraw(None, None) }
    }

    fn stroke(&self, geometry: &ID2D1PathGeometry, brush: &ID2D1SolidColorBrush, width: f32) {
        // SAFETY : la cible, la géométrie et le pinceau sont valides pendant le dessin ouvert.
        unsafe {
            self.target
                .DrawGeometry(geometry, brush, width, &self.style)
        };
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

impl Brushes {
    fn create(target: &ID2D1DCRenderTarget, look: &StrokeLook) -> Result<Self> {
        // SAFETY : la cible est valide ; les couleurs vivent jusqu'au retour des appels.
        unsafe {
            Ok(Self {
                outline: target.CreateSolidColorBrush(&to_d2d_color(look.outline_color), None)?,
                stroke: target.CreateSolidColorBrush(&to_d2d_color(look.outline_color), None)?,
            })
        }
    }
}

/// Bouts et angles arrondis : un trait à main levée n'a pas d'arêtes.
fn round_style(factory: &ID2D1Factory) -> Result<ID2D1StrokeStyle> {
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
    unsafe { factory.CreateStrokeStyle(&properties, None) }
}
