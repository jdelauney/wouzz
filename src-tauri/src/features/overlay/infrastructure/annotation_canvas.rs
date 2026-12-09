// Surface de dessin des annotations d'un écran : aussi grande que l'écran, redessinée en Direct2D
// seulement quand un trait change (jamais à chaque image). Pendant le maintien de Ctrl + Maj + D,
// le fond n'est pas tout à fait transparent (alpha 1, invisible) : une fenêtre en couches laisse
// passer la souris sur ses pixels totalement transparents, et la fenêtre doit la prendre.

use std::time::Instant;

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_SOLID, D2D1_LINE_JOIN_ROUND,
    D2D1_STROKE_STYLE_PROPERTIES, ID2D1DCRenderTarget, ID2D1Factory, ID2D1Geometry,
    ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::Result;

use super::annotation_geometry::stroke_geometry;
use super::pixel_surface::PixelSurface;
use super::ring_bitmap::{TRANSPARENT, to_d2d_color};
use crate::features::overlay::domain::annotation::{Annotations, ScreenArea, StrokeLook};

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

    /// Efface la surface puis dessine les traits de cet écran à l'instant `now` : tous les liserés
    /// d'abord, puis les traits par-dessus, pour qu'un trait ne recouvre pas le liseré d'un autre
    /// (chacun selon sa forme, et avec l'opacité de son fondu éventuel).
    pub fn draw(
        &self,
        annotations: &Annotations,
        look: &StrokeLook,
        is_catching_mouse: bool,
        now: Instant,
    ) -> Result<()> {
        let geometries = annotations
            .visible_on(self.area, now)
            .map(|(stroke, opacity)| {
                let pen = stroke.pen();
                let geometry =
                    stroke_geometry(&self.factory, stroke, self.area, look.thickness(&pen))?;
                Ok((geometry, pen, opacity))
            })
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
        for (geometry, pen, opacity) in &geometries {
            let outline_width = look.thickness(pen) + 2.0 * look.outline_width;
            self.stroke(geometry, &self.brushes.outline, outline_width, *opacity);
        }
        for (geometry, pen, opacity) in &geometries {
            // Un seul pinceau : sa couleur est posée juste avant chaque trait, selon son crayon.
            // SAFETY : le pinceau est valide ; la couleur vit jusqu'au retour de l'appel.
            unsafe { self.brushes.stroke.SetColor(&to_d2d_color(pen.color)) };
            self.stroke(
                geometry,
                &self.brushes.stroke,
                look.thickness(pen),
                *opacity,
            );
        }
        // SAFETY : le dessin commencé par `BeginDraw` ci-dessus se termine ici.
        unsafe { self.target.EndDraw(None, None) }
    }

    fn stroke(
        &self,
        geometry: &ID2D1Geometry,
        brush: &ID2D1SolidColorBrush,
        width: f32,
        opacity: f32,
    ) {
        // SAFETY : la cible, la géométrie et le pinceau sont valides pendant le dessin ouvert.
        unsafe {
            brush.SetOpacity(opacity);
            self.target
                .DrawGeometry(geometry, brush, width, &self.style)
        };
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
