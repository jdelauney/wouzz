// Réduction d'une image d'écran à la taille de la vidéo, quand l'écran n'est pas en 1080 px de
// haut (écran 4K, échelle 150 %…). L'encodeur de `windows-capture` rogne ou complète l'image au
// lieu de la réduire : sans cette étape, la vidéo ne couvrirait pas tout l'écran.
// Chaque pixel de sortie moyenne au plus 2 × 2 pixels de la source (exact pour une réduction par
// deux, une approximation correcte entre 1 et 2, sans flou quand les tailles sont égales). Le résultat est retourné de haut en bas : c'est la
// disposition que l'encodeur attend pour une image fournie en mémoire.

use crate::features::recording::domain::video_format::VideoSize;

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
    if !is_consistent(source, target) {
        return false;
    }
    let (out_width, out_height) = (target.width as usize, target.height as usize);
    output.resize(out_width * out_height * BYTES_PER_PIXEL, 0);
    for out_y in 0..out_height {
        // Retournement vertical : la première ligne de sortie vient du bas de la source.
        let row_y = out_height - 1 - out_y;
        let out_row =
            &mut output[out_y * out_width * BYTES_PER_PIXEL..][..out_width * BYTES_PER_PIXEL];
        fill_row(source, target, row_y, out_row);
    }
    true
}

fn is_consistent(source: &SourceImage<'_>, target: VideoSize) -> bool {
    let (width, height) = (source.width as usize, source.height as usize);
    width > 0
        && height > 0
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

fn fill_row(source: &SourceImage<'_>, target: VideoSize, row_y: usize, out_row: &mut [u8]) {
    let (src_width, src_height) = (source.width as usize, source.height as usize);
    let y0 = row_y * src_height / target.height as usize;
    let y1 = box_end(row_y, src_height, target.height as usize).max(y0);
    for (out_x, out_pixel) in out_row
        .as_chunks_mut::<BYTES_PER_PIXEL>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x0 = out_x * src_width / target.width as usize;
        let x1 = box_end(out_x, src_width, target.width as usize).max(x0);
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
