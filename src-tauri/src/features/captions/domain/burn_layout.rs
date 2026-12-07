// Où et comment une réplique s'écrit dans l'image : taille du texte (≈ 1/20 de la hauteur de l'image),
// coupure en trois lignes au plus, bandeau sombre centré en bas. Domaine pur : la largeur d'un texte
// est mesurée par l'appelant (`measure`), donc la règle se teste sans police ni écran.
//
// Garantie (spec US-013) : le bandeau reste toujours entièrement dans l'image, même pour une réplique
// très longue écrite à la main dans le `.srt`.

/// Hauteur du texte = hauteur de l'image / 20.
const TEXT_HEIGHT_DIVISOR: u32 = 20;
/// Lignes au plus dans le bandeau (une réplique générée en a deux ; une réplique corrigée à la main
/// peut en demander une de plus).
pub const MAX_BURNED_LINES: usize = 3;
/// Part de la largeur de l'image que le bandeau peut occuper, en pourcentage.
const MAX_BAND_WIDTH_PERCENT: u32 = 90;
/// Hauteur d'une ligne = hauteur du texte × 4 / 3 : la hauteur de la case d'une police comme Segoe UI,
/// pour que montants et jambages d'une ligne ne touchent pas la suivante.
const LINE_SPACING_NUMERATOR: u32 = 4;
const LINE_SPACING_DENOMINATOR: u32 = 3;
/// Marge autour du texte, dans le bandeau : hauteur du texte / 3.
const PADDING_DIVISOR: u32 = 3;
const ELLIPSIS: char = '…';
/// Plus petite taille de texte : sous cette taille l'image n'est plus une vidéo.
const MIN_TEXT_PX: u32 = 8;

/// Un rectangle de l'image, en pixels, origine en haut à gauche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BandRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Ce qu'il faut dessiner pour une réplique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CuePlacement {
    /// Hauteur du texte, en pixels.
    pub text_px: u32,
    /// Hauteur d'une ligne (texte et interligne), en pixels.
    pub line_px: u32,
    /// Marge entre le bord du bandeau et le texte, en pixels.
    pub padding_px: u32,
    pub lines: Vec<String>,
    /// Le bandeau sombre, dans l'image.
    pub band: BandRect,
}

/// La mise en page des répliques d'une vidéo de cette définition.
#[derive(Clone, Copy, Debug)]
pub struct BurnLayout {
    width: u32,
    height: u32,
}

impl BurnLayout {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Hauteur du texte : un vingtième de l'image.
    pub fn text_px(&self) -> u32 {
        (self.height / TEXT_HEIGHT_DIVISOR).max(MIN_TEXT_PX)
    }

    /// Place la réplique (`lines`, telles qu'écrites dans le `.srt`). `measure` donne la largeur en
    /// pixels d'un texte à la taille `text_px()`. `None` si la réplique n'a aucun texte.
    pub fn place(&self, lines: &[String], measure: &dyn Fn(&str) -> u32) -> Option<CuePlacement> {
        let text_px = self.text_px();
        let padding_px = text_px / PADDING_DIVISOR;
        let max_text = self.max_band_width().saturating_sub(2 * padding_px).max(1);
        let lines = fit_lines(lines, max_text, measure);
        if lines.is_empty() {
            return None;
        }
        let line_px = text_px * LINE_SPACING_NUMERATOR / LINE_SPACING_DENOMINATOR;
        let widest = lines.iter().map(|line| measure(line)).max().unwrap_or(0);
        let band = self.band_for(
            widest + 2 * padding_px,
            lines.len() as u32 * line_px + 2 * padding_px,
        );
        Some(CuePlacement {
            text_px,
            line_px,
            padding_px,
            lines,
            band,
        })
    }

    fn max_band_width(&self) -> u32 {
        self.width * MAX_BAND_WIDTH_PERCENT / 100
    }

    /// Bandeau centré, posé en bas : sa marge basse vaut la hauteur du texte, sans sortir de l'image.
    fn band_for(&self, width: u32, height: u32) -> BandRect {
        let width = width.min(self.width);
        let height = height.min(self.height);
        let bottom_margin = self.text_px();
        BandRect {
            x: (self.width - width) / 2,
            y: self.height.saturating_sub(height + bottom_margin),
            width,
            height,
        }
    }
}

/// Chaque ligne du `.srt` reste une ligne si elle tient ; sinon elle est coupée entre deux mots. Au-delà
/// de `MAX_BURNED_LINES`, la dernière ligne finit par « … ».
fn fit_lines(lines: &[String], max_width: u32, measure: &dyn Fn(&str) -> u32) -> Vec<String> {
    let mut fitted: Vec<String> = lines
        .iter()
        .flat_map(|line| wrap_line(line, max_width, measure))
        .collect();
    if fitted.len() > MAX_BURNED_LINES {
        fitted.truncate(MAX_BURNED_LINES);
        if let Some(last) = fitted.last_mut() {
            *last = with_ellipsis(last, max_width, measure);
        }
    }
    fitted
}

/// Coupe entre deux mots, au plus près de `max_width` ; un mot plus large que la ligne est coupé.
fn wrap_line(line: &str, max_width: u32, measure: &dyn Fn(&str) -> u32) -> Vec<String> {
    let mut wrapped: Vec<String> = Vec::new();
    let mut current = String::new();
    for piece in line
        .split_whitespace()
        .flat_map(|word| split_to_fit(word, max_width, measure))
    {
        let candidate = if current.is_empty() {
            piece.clone()
        } else {
            format!("{current} {piece}")
        };
        if measure(&candidate) <= max_width {
            current = candidate;
        } else {
            wrapped.push(std::mem::replace(&mut current, piece));
        }
    }
    if !current.is_empty() {
        wrapped.push(current);
    }
    wrapped
}

/// Un mot qui tient tel quel, sinon des morceaux qui tiennent chacun (au moins une lettre par morceau).
fn split_to_fit(word: &str, max_width: u32, measure: &dyn Fn(&str) -> u32) -> Vec<String> {
    if measure(word) <= max_width {
        return vec![word.to_string()];
    }
    let mut pieces: Vec<String> = Vec::new();
    let mut current = String::new();
    for letter in word.chars() {
        current.push(letter);
        if current.chars().count() > 1 && measure(&current) > max_width {
            current.pop();
            pieces.push(std::mem::take(&mut current));
            current.push(letter);
        }
    }
    pieces.push(current);
    pieces
}

/// La ligne, raccourcie lettre par lettre jusqu'à ce qu'elle et « … » tiennent dans `max_width`.
fn with_ellipsis(line: &str, max_width: u32, measure: &dyn Fn(&str) -> u32) -> String {
    let mut kept: Vec<char> = line.chars().collect();
    loop {
        let candidate: String = kept.iter().collect::<String>() + &ELLIPSIS.to_string();
        if measure(&candidate) <= max_width || kept.is_empty() {
            return candidate;
        }
        kept.pop();
    }
}
