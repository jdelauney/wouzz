// Image de l'anneau en mémoire (pixels BGRA à alpha prémultiplié), dessinée en Direct2D une seule
// fois : l'anneau ne change pas d'une image à l'autre, seule sa position change.

use std::ptr::null_mut;

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::core::{Error, Result};

use crate::features::overlay::domain::ring::{Color, Ring};

const TRANSPARENT: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};
/// Résolution de référence de Direct2D : une unité dessinée = un pixel.
const ONE_UNIT_PER_PIXEL_DPI: f32 = 96.0;

pub struct RingBitmap {
    device_context: HDC,
    bitmap: HBITMAP,
    previous_object: HGDIOBJ,
}

impl RingBitmap {
    pub fn render(ring: &Ring) -> Result<Self> {
        let size = ring.canvas_size();
        let device_context = create_memory_context()?;
        let bitmap = match create_pixel_buffer(device_context, size) {
            Ok(bitmap) => bitmap,
            Err(error) => {
                // SAFETY : le contexte vient d'être créé ici et n'est pas encore partagé.
                let _ = unsafe { DeleteDC(device_context) };
                return Err(error);
            }
        };
        // SAFETY : le contexte et l'image sont valides ; l'image est sélectionnée une seule fois.
        let previous_object = unsafe { SelectObject(device_context, bitmap.into()) };
        // Construit avant le dessin : si celui-ci échoue, `Drop` libère tout.
        let rendered = Self {
            device_context,
            bitmap,
            previous_object,
        };
        stroke_ring(&create_render_target(device_context, size)?, ring)?;
        Ok(rendered)
    }

    pub fn device_context(&self) -> HDC {
        self.device_context
    }
}

impl Drop for RingBitmap {
    fn drop(&mut self) {
        // SAFETY : les trois objets appartiennent à cette image et ne servent plus après sa fin.
        unsafe {
            SelectObject(self.device_context, self.previous_object);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.device_context);
        }
    }
}

fn create_memory_context() -> Result<HDC> {
    // SAFETY : appel GDI sans pointeur ; `None` = contexte compatible avec l'écran.
    let device_context = unsafe { CreateCompatibleDC(None) };
    if device_context.is_invalid() {
        return Err(Error::from_thread());
    }
    Ok(device_context)
}

/// Tampon de pixels carré, lignes du haut vers le bas (hauteur négative), comme Direct2D.
fn create_pixel_buffer(device_context: HDC, size: i32) -> Result<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = null_mut();
    // SAFETY : `info` et `pixels` vivent jusqu'au retour ; GDI possède la mémoire des pixels.
    unsafe {
        CreateDIBSection(
            Some(device_context),
            &info,
            DIB_RGB_COLORS,
            &mut pixels,
            None,
            0,
        )
    }
}

/// Cible de dessin Direct2D liée au contexte mémoire, en pixels BGRA prémultipliés.
fn create_render_target(device_context: HDC, size: i32) -> Result<ID2D1DCRenderTarget> {
    // SAFETY : création d'une fabrique Direct2D sans options ni pointeur à garder.
    let factory: ID2D1Factory =
        unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
    let properties = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: ONE_UNIT_PER_PIXEL_DPI,
        dpiY: ONE_UNIT_PER_PIXEL_DPI,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    };
    let area = RECT {
        left: 0,
        top: 0,
        right: size,
        bottom: size,
    };
    // SAFETY : `properties` et `area` vivent pendant les appels ; le contexte est valide.
    unsafe {
        let target = factory.CreateDCRenderTarget(&properties)?;
        target.BindDC(device_context, &area)?;
        Ok(target)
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

fn to_d2d_color(color: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: f32::from(color.red) / 255.0,
        g: f32::from(color.green) / 255.0,
        b: f32::from(color.blue) / 255.0,
        a: 1.0,
    }
}
