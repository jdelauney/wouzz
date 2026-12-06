// Surface de pixels rectangulaire en mémoire (BGRA à alpha prémultiplié) sur laquelle Direct2D dessine,
// et que le calque recopie dans ses fenêtres. Partagée par l'anneau, les ondes de clic et le bandeau des touches.

use std::ptr::null_mut;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory,
    ID2D1DCRenderTarget, ID2D1Factory,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::core::{Error, Result};

/// Résolution de référence de Direct2D : une unité dessinée = un pixel.
const ONE_UNIT_PER_PIXEL_DPI: f32 = 96.0;

pub struct PixelSurface {
    device_context: HDC,
    bitmap: HBITMAP,
    previous_object: HGDIOBJ,
    width: i32,
    height: i32,
}

impl PixelSurface {
    /// Crée une surface carrée de `size` pixels de côté, transparente.
    pub fn create(size: i32) -> Result<Self> {
        Self::create_rect(size, size)
    }

    /// Crée une surface transparente de `width` sur `height` pixels.
    pub fn create_rect(width: i32, height: i32) -> Result<Self> {
        let device_context = create_memory_context()?;
        let bitmap = match create_pixel_buffer(device_context, width, height) {
            Ok(bitmap) => bitmap,
            Err(error) => {
                // SAFETY : le contexte vient d'être créé ici et n'est pas encore partagé.
                let _ = unsafe { DeleteDC(device_context) };
                return Err(error);
            }
        };
        // SAFETY : le contexte et l'image sont valides ; l'image est sélectionnée une seule fois.
        let previous_object = unsafe { SelectObject(device_context, bitmap.into()) };
        Ok(Self {
            device_context,
            bitmap,
            previous_object,
            width,
            height,
        })
    }

    pub fn device_context(&self) -> HDC {
        self.device_context
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    /// Cible de dessin Direct2D liée à la surface, en pixels BGRA prémultipliés.
    pub fn render_target(&self) -> Result<ID2D1DCRenderTarget> {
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
            right: self.width,
            bottom: self.height,
        };
        // SAFETY : `properties` et `area` vivent pendant les appels ; le contexte est valide.
        unsafe {
            let target = factory.CreateDCRenderTarget(&properties)?;
            target.BindDC(self.device_context, &area)?;
            Ok(target)
        }
    }
}

impl Drop for PixelSurface {
    fn drop(&mut self) {
        // SAFETY : les trois objets appartiennent à cette surface et ne servent plus après sa fin.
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

/// Tampon de pixels, lignes du haut vers le bas (hauteur négative), comme Direct2D.
fn create_pixel_buffer(device_context: HDC, width: i32, height: i32) -> Result<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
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
