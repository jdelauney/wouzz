// Dessine une réplique sur une image : texte anticrénelé par GDI, sur un bandeau semi-transparent,
// dans le style choisi (police, taille, couleurs, opacité du fond ; d'origine : Segoe UI blanc sur noir). GDI (déjà dans la pile, fonctionnalité `Win32_Graphics_Gdi`) suffit pour du texte
// posé une fois par réplique : le texte est dessiné dans une petite image mémoire (le « masque »),
// puis mélangé à chaque image de la réplique ; le masque est gardé tant que la réplique ne change pas.
//
// Les images sont en BGRA, ligne du bas d'abord (le sens de l'encodeur) ; la mise en page du domaine
// (`BurnLayout`) raisonne en lignes depuis le haut, la conversion se fait ici.

use std::ffi::c_void;

use windows::Win32::Foundation::{COLORREF, SIZE};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DEFAULT_PITCH,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, FF_DONTCARE, FW_NORMAL, GdiFlush,
    GetTextExtentPoint32W, HBITMAP, HDC, HFONT, HGDIOBJ, OUT_DEFAULT_PRECIS, SelectObject,
    SetBkMode, SetTextColor, TRANSPARENT, TextOutW,
};
use windows::core::PCWSTR;

use crate::features::captions::domain::burn_layout::{BandRect, BurnLayout, CuePlacement};
use crate::features::recording::domain::video_format::VideoSize;
use crate::features::settings::domain::caption_style::CaptionStyle;

const BYTES_PER_PIXEL: usize = 4;
const MAX_CHANNEL: u32 = 255;

/// Le bandeau : sa couleur (rouge, vert, bleu) et son opacité sur 255.
#[derive(Clone, Copy)]
struct Band {
    rgb: [u8; 3],
    opacity: u32,
}

impl Band {
    fn of(style: &CaptionStyle) -> Self {
        // Le style donne des pour cent (0 à 100) ; au-delà, l'opacité reste pleine, jamais de débordement.
        let percent = u32::from(style.background_opacity).min(100);
        Self {
            rgb: style.background.rgb(),
            opacity: (percent * MAX_CHANNEL + 50) / 100,
        }
    }
}

/// Le masque se dessine en blanc : sa couverture sert d'alpha, la couleur du texte vient au mélange.
const MASK_TEXT: COLORREF = COLORREF(0x00FF_FFFF);

/// La police de la mesure et du dessin : une seule taille pour toute la vidéo.
struct TextFont {
    dc: HDC,
    font: HFONT,
    previous: HGDIOBJ,
}

impl TextFont {
    fn create(text_px: u32, style: &CaptionStyle) -> Self {
        // Nom de la police en UTF-16 terminé par 0 ; il vit jusqu'à la fin de l'appel.
        let face: Vec<u16> = style.font.face_name().encode_utf16().chain([0]).collect();
        // SAFETY : un contexte mémoire et une police créés ici, défaits dans `Drop`.
        unsafe {
            let dc = CreateCompatibleDC(None);
            let font = CreateFontW(
                -(text_px as i32),
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(face.as_ptr()),
            );
            let previous = SelectObject(dc, font.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, MASK_TEXT);
            Self { dc, font, previous }
        }
    }

    /// Largeur du texte, en pixels.
    fn width_of(&self, text: &str) -> u32 {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        // SAFETY : `size` vit pendant l'appel ; `dc` porte la police.
        let is_measured = unsafe { GetTextExtentPoint32W(self.dc, &units, &mut size) }.as_bool();
        if is_measured {
            size.cx.max(0) as u32
        } else {
            0
        }
    }
}

impl Drop for TextFont {
    fn drop(&mut self) {
        // SAFETY : ce qui a été créé dans `create`, rendu dans l'ordre inverse.
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.font.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Une réplique prête à être mélangée : son bandeau et, pour chaque pixel du bandeau, la part de texte.
struct Rendered {
    band: BandRect,
    coverage: Vec<u8>,
}

/// Ce qui décide du dessin d'une réplique : laquelle, et où est la bulle caméra à cet instant.
type CacheKey = (usize, Option<BandRect>);

/// Dessine les répliques d'une vidéo ; garde le masque de la dernière réplique dessinée.
pub struct CaptionPainter {
    size: VideoSize,
    layout: BurnLayout,
    font: TextFont,
    /// Couleur du texte (rouge, vert, bleu) mélangée selon la couverture.
    text_rgb: [u8; 3],
    band_style: Band,
    /// La dernière réplique dessinée, avec la bulle qu'elle évitait : l'une ou l'autre change, on redessine.
    cached: Option<(CacheKey, Option<Rendered>)>,
}

impl CaptionPainter {
    pub fn new(size: VideoSize, style: &CaptionStyle) -> Self {
        let layout = BurnLayout::with_text_height_divisor(
            size.width,
            size.height,
            style.size.height_divisor(),
        );
        Self {
            size,
            layout,
            font: TextFont::create(layout.text_px(), style),
            text_rgb: style.text_color.rgb(),
            band_style: Band::of(style),
            cached: None,
        }
    }

    /// Mélange la réplique `index` (de lignes `lines`) à l'image `pixels`, au-dessus de `bubble` si elle
    /// la croise. L'index sert à reconnaître la réplique d'une image à l'autre.
    pub fn paint(
        &mut self,
        pixels: &mut [u8],
        index: usize,
        lines: &[String],
        bubble: Option<BandRect>,
    ) {
        let key = (index, bubble);
        if self.cached.as_ref().is_none_or(|(known, _)| *known != key) {
            self.cached = Some((key, self.render(lines, bubble)));
        }
        if let Some((_, Some(rendered))) = &self.cached {
            blend(pixels, self.size, rendered, self.band_style, self.text_rgb);
        }
    }

    fn render(&self, lines: &[String], bubble: Option<BandRect>) -> Option<Rendered> {
        let placement =
            self.layout
                .place_avoiding(lines, &|text| self.font.width_of(text), bubble)?;
        let coverage = self.draw_text(&placement)?;
        Some(Rendered {
            band: placement.band,
            coverage,
        })
    }

    /// Le texte en blanc sur noir dans une image mémoire de la taille du bandeau ; on en garde le blanc.
    fn draw_text(&self, placement: &CuePlacement) -> Option<Vec<u8>> {
        let (width, height) = (placement.band.width as i32, placement.band.height as i32);
        let length = (width * height) as usize * BYTES_PER_PIXEL;
        let mut bits = std::ptr::null_mut();
        let bitmap = create_section(self.font.dc, placement.band, &mut bits)?;
        // SAFETY : la section mémoire est choisie dans le contexte, lue pendant sa vie, puis défaite ;
        // `bits` pointe `length` octets valides tant que la section existe.
        unsafe {
            let previous = SelectObject(self.font.dc, bitmap.into());
            std::ptr::write_bytes(bits.cast::<u8>(), 0, length);
            self.draw_lines(placement);
            let _ = GdiFlush();
            let coverage = coverage_of(std::slice::from_raw_parts(bits.cast::<u8>(), length));
            SelectObject(self.font.dc, previous);
            let _ = DeleteObject(bitmap.into());
            Some(coverage)
        }
    }

    /// Chaque ligne, centrée dans le bandeau.
    fn draw_lines(&self, placement: &CuePlacement) {
        for (row, line) in placement.lines.iter().enumerate() {
            let units: Vec<u16> = line.encode_utf16().collect();
            let x = placement
                .band
                .width
                .saturating_sub(self.font.width_of(line))
                / 2;
            let y = placement.padding_px + row as u32 * placement.line_px;
            // SAFETY : écrit dans l'image mémoire choisie dans le contexte par `draw_text`.
            let _ = unsafe { TextOutW(self.font.dc, x as i32, y as i32, &units) };
        }
    }
}

/// Une section DIB de la taille du bandeau, 32 bits, lignes depuis le haut ; `bits` reçoit ses pixels.
/// Défaite par l'appelant (`DeleteObject`) une fois lue.
fn create_section(dc: HDC, band: BandRect, bits: &mut *mut c_void) -> Option<HBITMAP> {
    let header = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: band.width as i32,
        // Hauteur négative : lignes depuis le haut, comme la mise en page.
        biHeight: -(band.height as i32),
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let info = BITMAPINFO {
        bmiHeader: header,
        ..Default::default()
    };
    // SAFETY : `info` vit pendant l'appel ; `bits` reçoit l'adresse des pixels de la section créée.
    unsafe { CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, bits, None, 0) }.ok()
}

/// La part de blanc de chaque pixel. Texte gris sur gris : n'importe quel canal la donne.
fn coverage_of(drawn: &[u8]) -> Vec<u8> {
    drawn
        .as_chunks::<BYTES_PER_PIXEL>()
        .0
        .iter()
        .map(|pixel| pixel[1])
        .collect()
}

/// Colore le bandeau puis y pose le texte, selon sa couverture. `pixels` est en BGRA, ligne du bas d'abord.
fn blend(pixels: &mut [u8], size: VideoSize, rendered: &Rendered, band_style: Band, text: [u8; 3]) {
    let band = rendered.band;
    let (image_width, image_height) = (size.width as usize, size.height as usize);
    for row in 0..band.height as usize {
        // Ligne du bandeau (depuis le haut) vers la ligne de la mémoire (depuis le bas).
        let memory_row = image_height - 1 - (band.y as usize + row);
        let start = (memory_row * image_width + band.x as usize) * BYTES_PER_PIXEL;
        let Some(target) = pixels.get_mut(start..start + band.width as usize * BYTES_PER_PIXEL)
        else {
            return;
        };
        let masks = &rendered.coverage[row * band.width as usize..][..band.width as usize];
        let pixels_of_row = target.as_chunks_mut::<BYTES_PER_PIXEL>().0.iter_mut();
        for (pixel, &coverage) in pixels_of_row.zip(masks) {
            blend_pixel(pixel, band_style, text, u32::from(coverage));
        }
    }
}

/// Un pixel BGRA : le fond du bandeau par-dessus l'image, puis le texte selon sa couverture.
fn blend_pixel(pixel: &mut [u8; BYTES_PER_PIXEL], band_style: Band, text: [u8; 3], coverage: u32) {
    // Les canaux de l'image sont dans l'ordre bleu, vert, rouge ; ceux du style, rouge, vert, bleu.
    for (channel, (&band_value, &text_value)) in pixel
        .iter_mut()
        .zip(band_style.rgb.iter().rev().zip(text.iter().rev()))
    {
        let darkened = (u32::from(*channel) * (MAX_CHANNEL - band_style.opacity)
            + u32::from(band_value) * band_style.opacity)
            / MAX_CHANNEL;
        *channel = ((darkened * (MAX_CHANNEL - coverage) + u32::from(text_value) * coverage)
            / MAX_CHANNEL) as u8;
    }
}
