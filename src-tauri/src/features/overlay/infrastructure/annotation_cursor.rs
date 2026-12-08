// Le curseur « crayon » du dessin : une petite image BGRA calculée ici (pointe en bas à gauche,
// corps rouge corail bordé du liseré sombre) portant dans son coin bas droit le signe de la forme
// active (US-030), puis donnée à Windows. Aucune ressource externe.

use std::ptr::null_mut;

use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HBITMAP,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HCURSOR, ICONINFO};
use windows::core::Result;

use super::annotation_sign::paint_sign;
use crate::features::overlay::domain::annotation_shape::AnnotationShape;

/// Côté de l'image du curseur, en pixels.
const SIZE: usize = 32;
/// Demi-largeur du corps du crayon et épaisseur du liseré, en pixels.
const HALF_WIDTH: f32 = 3.0;
const OUTLINE: f32 = 1.5;
/// Longueur de la pointe qui s'effile, et de sa mine sombre.
const TIP_LENGTH: f32 = 8.0;
const LEAD_LENGTH: f32 = 4.0;
const BODY_COLOR: u32 = 0xFFE9_504D;
const OUTLINE_COLOR: u32 = 0xFF09_090B;

/// Pixels du crayon (BGRA, ligne du haut d'abord) : la pointe est à `(0, SIZE - 1)`, le corps monte
/// en diagonale vers le coin haut droit ; le signe de `shape` est dans le coin bas droit.
pub fn pencil_pixels(shape: AnnotationShape) -> Vec<u32> {
    let last = (SIZE - 1) as f32;
    let mut pixels = vec![0; SIZE * SIZE];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32, y as f32 - last);
            let along = (dx - dy) / std::f32::consts::SQRT_2;
            let across = ((dx + dy) / std::f32::consts::SQRT_2).abs();
            pixels[y * SIZE + x] = pencil_color(along, across);
        }
    }
    paint_sign(&mut pixels, SIZE, shape, BODY_COLOR, OUTLINE_COLOR);
    pixels
}

/// Couleur d'un point à `along` de la pointe, le long du crayon, et à `across` de son axe.
fn pencil_color(along: f32, across: f32) -> u32 {
    let half_width = HALF_WIDTH.min(along * HALF_WIDTH / TIP_LENGTH);
    if along < 0.0 || across > half_width + OUTLINE {
        return 0;
    }
    if across > half_width || along < LEAD_LENGTH {
        OUTLINE_COLOR
    } else {
        BODY_COLOR
    }
}

/// Crée le curseur crayon de `shape` ; la pointe est le point actif. Windows en garde une copie des images.
pub fn create_pencil_cursor(shape: AnnotationShape) -> Result<HCURSOR> {
    let color = create_color_bitmap(&pencil_pixels(shape))?;
    // Le masque est exigé par Windows mais ignoré : l'image couleur porte son propre alpha.
    let mask_bits = [0u8; SIZE * SIZE / 8];
    // SAFETY : `mask_bits` vit jusqu'au retour ; GDI en copie le contenu.
    let mask = unsafe {
        CreateBitmap(
            SIZE as i32,
            SIZE as i32,
            1,
            1,
            Some(mask_bits.as_ptr().cast()),
        )
    };
    let info = ICONINFO {
        fIcon: false.into(),
        xHotspot: 0,
        yHotspot: (SIZE - 1) as u32,
        hbmMask: mask,
        hbmColor: color,
    };
    // SAFETY : `info` vit jusqu'au retour ; Windows copie les images, qu'on libère juste après.
    let icon = unsafe { CreateIconIndirect(&info) };
    // SAFETY : images créées ici, copiées par Windows (ou inutiles en cas d'échec).
    unsafe {
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
    }
    Ok(HCURSOR(icon?.0))
}

fn create_color_bitmap(pixels: &[u32]) -> Result<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIZE as i32,
            biHeight: -(SIZE as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut target = null_mut();
    // SAFETY : `info` et `target` vivent jusqu'au retour ; GDI possède la mémoire des pixels.
    let bitmap = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut target, None, 0)? };
    // SAFETY : la mémoire de l'image fait exactement `SIZE * SIZE` pixels de 4 octets.
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), target.cast::<u32>(), pixels.len()) };
    Ok(bitmap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pencil_tip_is_drawn_at_the_bottom_left_corner() {
        let pixels = pencil_pixels(AnnotationShape::Free);
        assert_ne!(pixels[(SIZE - 1) * SIZE], 0);
    }

    #[test]
    fn the_corner_opposite_the_tip_is_transparent() {
        let pixels = pencil_pixels(AnnotationShape::Arrow);
        assert_eq!(pixels[(SIZE - 1) * SIZE + SIZE - 1], 0);
    }

    #[test]
    fn the_pencil_body_is_coral() {
        assert_eq!(pencil_color(20.0, 0.0), BODY_COLOR);
        assert_eq!(pencil_color(20.0, HALF_WIDTH + 1.0), OUTLINE_COLOR);
        assert_eq!(pencil_color(20.0, HALF_WIDTH + OUTLINE + 1.0), 0);
    }
}
