// Réduction d'une image d'écran à la taille de la vidéo, quand l'écran n'est pas en 1080 px de
// haut (écran 4K, échelle 150 %…). L'encodeur de `windows-capture` rogne ou complète l'image au
// lieu de la réduire : sans cette étape, la vidéo ne couvrirait pas tout l'écran.
// Chaque pixel de sortie moyenne au plus 2 × 2 pixels de la source (exact pour une réduction par
// deux, une approximation correcte entre 1 et 2, sans flou quand les tailles sont égales). Le résultat est retourné de haut en bas : c'est la
// disposition que l'encodeur attend pour une image fournie en mémoire.
// Le même calcul peut partir d'une zone de l'image seulement (le zoom en direct) : la zone est alors
// agrandie ou réduite à la taille de la vidéo, au plus proche voisin quand elle est agrandie.

use crate::features::recording::domain::video_format::VideoSize;
use crate::features::zoom::domain::visible_area::PixelRect;

const BYTES_PER_PIXEL: usize = 4;

/// Image source en mémoire : pixels BGRA, `pitch` octets d'une ligne à la suivante.
pub struct SourceImage<'a> {
    pub pixels: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub pitch: usize,
}

/// Réduit `source` à `target` et range le résultat dans `output` (réutilisé d'une image à l'autre).
/// Renvoie `false` sans rien écrire si la source est incohérente (vide, plus courte que prévu).
pub fn scale_flipped(source: &SourceImage<'_>, target: VideoSize, output: &mut Vec<u8>) -> bool {
    scale_region_flipped(
        source,
        PixelRect::full(source.width, source.height),
        target,
        output,
    )
}

/// Comme `scale_flipped`, mais à partir de `region` seulement. Renvoie `false` sans rien écrire si la
/// zone sort de l'image ou si la source est incohérente.
pub fn scale_region_flipped(
    source: &SourceImage<'_>,
    region: PixelRect,
    target: VideoSize,
    output: &mut Vec<u8>,
) -> bool {
    if !is_consistent(source, region, target) {
        return false;
    }
    let (out_width, out_height) = (target.width as usize, target.height as usize);
    output.resize(out_width * out_height * BYTES_PER_PIXEL, 0);
    for out_y in 0..out_height {
        // Retournement vertical : la première ligne de sortie vient du bas de la source.
        let row_y = out_height - 1 - out_y;
        let out_row =
            &mut output[out_y * out_width * BYTES_PER_PIXEL..][..out_width * BYTES_PER_PIXEL];
        fill_row(source, region, target, row_y, out_row);
    }
    true
}

fn is_consistent(source: &SourceImage<'_>, region: PixelRect, target: VideoSize) -> bool {
    let (width, height) = (source.width as usize, source.height as usize);
    width > 0
        && height > 0
        && region.width > 0
        && region.height > 0
        && u64::from(region.x) + u64::from(region.width) <= u64::from(source.width)
        && u64::from(region.y) + u64::from(region.height) <= u64::from(source.height)
        && target.width > 0
        && target.height > 0
        && source.pitch >= width * BYTES_PER_PIXEL
        && source.pixels.len() >= source.pitch * (height - 1) + width * BYTES_PER_PIXEL
}

/// Dernier pixel source couvert par le pixel de sortie `index` (le même que le premier quand la
/// réduction est de 1 pour 1 : l'image n'est alors pas floutée).
fn box_end(index: usize, source_len: usize, target_len: usize) -> usize {
    ((index + 1) * source_len / target_len)
        .saturating_sub(1)
        .min(source_len - 1)
}

fn fill_row(
    source: &SourceImage<'_>,
    region: PixelRect,
    target: VideoSize,
    row_y: usize,
    out_row: &mut [u8],
) {
    let (src_width, src_height) = (region.width as usize, region.height as usize);
    let (base_x, base_y) = (region.x as usize, region.y as usize);
    let y0 = base_y + row_y * src_height / target.height as usize;
    let y1 = (base_y + box_end(row_y, src_height, target.height as usize)).max(y0);
    for (out_x, out_pixel) in out_row
        .as_chunks_mut::<BYTES_PER_PIXEL>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x0 = base_x + out_x * src_width / target.width as usize;
        let x1 = (base_x + box_end(out_x, src_width, target.width as usize)).max(x0);
        let taps = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
        for (channel, value) in out_pixel.iter_mut().enumerate() {
            let sum: u32 = taps
                .iter()
                .map(|&(x, y)| {
                    u32::from(source.pixels[y * source.pitch + x * BYTES_PER_PIXEL + channel])
                })
                .sum();
            *value = (sum / 4) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gray_rows(rows: &[u8]) -> Vec<u8> {
        rows.iter()
            .flat_map(|&v| [v, v, v, 255, v, v, v, 255])
            .collect()
    }

    #[test]
    fn halves_the_image_by_averaging_and_flips_it() {
        // Source 2 × 4 (deux colonnes identiques) : lignes 0, 100, 200, 40.
        let pixels = gray_rows(&[0, 100, 200, 40]);
        let source = SourceImage {
            pixels: &pixels,
            width: 2,
            height: 4,
            pitch: 8,
        };
        let mut output = Vec::new();
        let target = VideoSize {
            width: 1,
            height: 2,
        };
        assert!(scale_flipped(&source, target, &mut output));
        // Ligne du bas (200, 40) d'abord : moyenne 120 ; puis (0, 100) : 50.
        assert_eq!(output, vec![120, 120, 120, 255, 50, 50, 50, 255]);
    }

    #[test]
    fn same_size_only_flips() {
        let pixels = gray_rows(&[10, 20]);
        let source = SourceImage {
            pixels: &pixels,
            width: 2,
            height: 2,
            pitch: 8,
        };
        let mut output = Vec::new();
        let target = VideoSize {
            width: 2,
            height: 2,
        };
        assert!(scale_flipped(&source, target, &mut output));
        assert_eq!(output[0], 20);
        assert_eq!(output[8], 10);
    }

    #[test]
    fn a_full_region_gives_the_same_result_as_no_region() {
        let pixels = gray_rows(&[0, 100, 200, 40]);
        let source = SourceImage {
            pixels: &pixels,
            width: 2,
            height: 4,
            pitch: 8,
        };
        let target = VideoSize {
            width: 1,
            height: 2,
        };
        let (mut plain, mut region) = (Vec::new(), Vec::new());
        assert!(scale_flipped(&source, target, &mut plain));
        assert!(scale_region_flipped(
            &source,
            PixelRect::full(2, 4),
            target,
            &mut region
        ));
        assert_eq!(plain, region);
    }

    #[test]
    fn a_region_is_enlarged_to_the_target_and_flipped() {
        // Source 2 × 4 : lignes 0, 100, 200, 40 ; on garde les lignes 1 et 2 (100, 200) d'une colonne.
        let pixels = gray_rows(&[0, 100, 200, 40]);
        let source = SourceImage {
            pixels: &pixels,
            width: 2,
            height: 4,
            pitch: 8,
        };
        let region = PixelRect {
            x: 1,
            y: 1,
            width: 1,
            height: 2,
        };
        let target = VideoSize {
            width: 2,
            height: 4,
        };
        let mut output = Vec::new();
        assert!(scale_region_flipped(&source, region, target, &mut output));
        // De bas en haut : 200, 200, 100, 100 ; chaque ligne a ses 2 pixels identiques.
        let rows: Vec<u8> = output.chunks(8).map(|row| row[0]).collect();
        assert_eq!(rows, vec![200, 200, 100, 100]);
    }

    #[test]
    fn refuses_a_region_outside_the_image() {
        let pixels = gray_rows(&[10, 20]);
        let source = SourceImage {
            pixels: &pixels,
            width: 2,
            height: 2,
            pitch: 8,
        };
        let region = PixelRect {
            x: 1,
            y: 0,
            width: 2,
            height: 2,
        };
        let target = VideoSize {
            width: 2,
            height: 2,
        };
        assert!(!scale_region_flipped(
            &source,
            region,
            target,
            &mut Vec::new()
        ));
    }

    #[test]
    fn refuses_a_truncated_source() {
        let pixels = vec![0u8; 4];
        let source = SourceImage {
            pixels: &pixels,
            width: 2,
            height: 2,
            pitch: 8,
        };
        let mut output = Vec::new();
        assert!(!scale_flipped(
            &source,
            VideoSize {
                width: 2,
                height: 2
            },
            &mut output
        ));
    }
}
