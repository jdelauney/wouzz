// Dessin du bandeau des touches : un fond arrondi bordé d'un filet violet puis d'un liseré sombre
// (lisible sur fond clair comme sombre), le raccourci écrit dedans en chasse fixe (Direct2D +
// DirectWrite). La surface a une taille fixe, le bandeau s'y centre : seule l'image change, jamais
// la fenêtre, et rien n'est redessiné tant que le texte reste le même.

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
    ID2D1DCRenderTarget, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_METRICS, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection, IDWriteTextFormat,
    IDWriteTextLayout,
};
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::{PCWSTR, Result, w};

use super::pixel_surface::PixelSurface;
use super::ring_bitmap::{TRANSPARENT, to_d2d_color};
use crate::features::overlay::domain::keys_banner::{
    Align, BORDER_COLOR, BannerMetrics, FILL_COLOR, FONT_FAMILIES, OUTLINE_COLOR, TEXT_COLOR,
};
use crate::features::overlay::domain::ring::Color;

/// Les quatre pinceaux du bandeau.
struct Brushes {
    outline: ID2D1SolidColorBrush,
    border: ID2D1SolidColorBrush,
    fill: ID2D1SolidColorBrush,
    text: ID2D1SolidColorBrush,
}

pub struct BannerCanvas {
    // La cible est déclarée avant la surface : elle est libérée avant le contexte qu'elle utilise.
    target: ID2D1DCRenderTarget,
    surface: PixelSurface,
    dwrite: IDWriteFactory,
    format: IDWriteTextFormat,
    metrics: BannerMetrics,
    /// De quel côté de la surface le bandeau se range (position choisie dans les Réglages).
    align: Align,
}

impl BannerCanvas {
    /// Surface et police prêtes pour un écran dont l'échelle et la taille du texte ont produit `metrics`.
    pub fn create(metrics: BannerMetrics, align: Align) -> Result<Self> {
        let surface = PixelSurface::create_rect(
            metrics.canvas_width.ceil() as i32,
            metrics.canvas_height.ceil() as i32,
        )?;
        let target = surface.render_target()?;
        // SAFETY : la cible vient d'être créée et n'est pas encore partagée.
        unsafe { target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE) };
        // SAFETY : création d'une fabrique DirectWrite partagée, sans pointeur à garder.
        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
        let format = create_text_format(&dwrite, metrics.font_size)?;
        Ok(Self {
            target,
            surface,
            dwrite,
            format,
            metrics,
            align,
        })
    }

    pub fn device_context(&self) -> HDC {
        self.surface.device_context()
    }

    pub fn size(&self) -> SIZE {
        SIZE {
            cx: self.surface.width(),
            cy: self.surface.height(),
        }
    }

    pub fn metrics(&self) -> &BannerMetrics {
        &self.metrics
    }

    /// Efface la surface puis dessine le bandeau portant `text`, centré.
    pub fn draw(&self, text: &str) -> Result<()> {
        let (layout, text_metrics) = self.lay_out(text)?;
        let outer = self.outer_rect(text_metrics.width, text_metrics.height);
        let brushes = self.create_brushes()?;
        // SAFETY : la cible est valide ; le dessin ouvert ici est fermé par `EndDraw` plus bas.
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&TRANSPARENT));
        }
        self.fill_layers(&outer, &brushes);
        let origin = self.text_origin(&outer);
        // SAFETY : la cible, le texte mis en forme et le pinceau sont valides pendant le dessin ;
        // le dessin commencé par `BeginDraw` ci-dessus se termine par `EndDraw`.
        unsafe {
            self.target
                .DrawTextLayout(origin, &layout, &brushes.text, D2D1_DRAW_TEXT_OPTIONS_NONE);
            self.target.EndDraw(None, None)
        }
    }

    /// Texte mis en forme sur une ligne, et sa taille une fois dessiné.
    fn lay_out(&self, text: &str) -> Result<(IDWriteTextLayout, DWRITE_TEXT_METRICS)> {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let max_width = self.metrics.canvas_width - 2.0 * self.edge_width();
        // SAFETY : le format et la fabrique sont valides ; `utf16` vit jusqu'au retour de l'appel.
        let layout = unsafe {
            self.dwrite.CreateTextLayout(
                &utf16,
                &self.format,
                max_width,
                self.metrics.canvas_height,
            )?
        };
        let mut text_metrics = DWRITE_TEXT_METRICS::default();
        // SAFETY : `text_metrics` vit jusqu'au retour de l'appel.
        unsafe { layout.GetMetrics(&mut text_metrics)? };
        Ok((layout, text_metrics))
    }

    /// Épaisseur du liseré et du filet réunis, de chaque côté.
    fn edge_width(&self) -> f32 {
        self.metrics.outline_width + self.metrics.border_width
    }

    /// Rectangle extérieur (liseré compris) d'un bandeau dont le texte mesure `text_width` sur
    /// `text_height`, centré dans la surface et jamais plus large qu'elle.
    fn outer_rect(&self, text_width: f32, text_height: f32) -> D2D_RECT_F {
        let metrics = &self.metrics;
        let width =
            (text_width + 2.0 * (metrics.padding_x + self.edge_width())).min(metrics.canvas_width);
        let height = text_height + 2.0 * (metrics.padding_y + self.edge_width());
        let left = self.align.left_in(metrics.canvas_width, width);
        let top = (metrics.canvas_height - height) / 2.0;
        D2D_RECT_F {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    /// Liseré sombre, filet violet puis fond : trois fonds arrondis, chacun plus petit que le précédent.
    fn fill_layers(&self, outer: &D2D_RECT_F, brushes: &Brushes) {
        let border = inset(outer, self.metrics.outline_width);
        let fill = inset(&border, self.metrics.border_width);
        for (rect, brush) in [
            (outer, &brushes.outline),
            (&border, &brushes.border),
            (&fill, &brushes.fill),
        ] {
            let rounded = D2D1_ROUNDED_RECT {
                rect: *rect,
                radiusX: (rect.bottom - rect.top) / 2.0,
                radiusY: (rect.bottom - rect.top) / 2.0,
            };
            // SAFETY : la cible et le pinceau sont valides pendant le dessin ouvert par `draw`.
            unsafe { self.target.FillRoundedRectangle(&rounded, brush) };
        }
    }

    /// Coin haut gauche du texte : dans le fond, après le liseré, le filet et l'espace intérieur.
    fn text_origin(&self, outer: &D2D_RECT_F) -> Vector2 {
        Vector2 {
            x: outer.left + self.edge_width() + self.metrics.padding_x,
            y: outer.top + self.edge_width() + self.metrics.padding_y,
        }
    }

    fn create_brushes(&self) -> Result<Brushes> {
        Ok(Brushes {
            outline: self.brush(OUTLINE_COLOR)?,
            border: self.brush(BORDER_COLOR)?,
            fill: self.brush(FILL_COLOR)?,
            text: self.brush(TEXT_COLOR)?,
        })
    }

    fn brush(&self, color: Color) -> Result<ID2D1SolidColorBrush> {
        let color: D2D1_COLOR_F = to_d2d_color(color);
        // SAFETY : la cible est valide ; le pinceau rendu vit tant que l'appelant dessine.
        unsafe { self.target.CreateSolidColorBrush(&color, None) }
    }
}

fn inset(rect: &D2D_RECT_F, amount: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: rect.left + amount,
        top: rect.top + amount,
        right: rect.right - amount,
        bottom: rect.bottom - amount,
    }
}

/// Texte sur une seule ligne, dans la première police mono de secours installée (design § 7).
fn create_text_format(dwrite: &IDWriteFactory, font_size: f32) -> Result<IDWriteTextFormat> {
    let family = first_installed_family(dwrite);
    // SAFETY : `family` est terminée par un zéro et vit jusqu'au retour de l'appel ; les autres
    // paramètres sont des valeurs ou des chaînes statiques.
    let format = unsafe {
        dwrite.CreateTextFormat(
            PCWSTR(family.as_ptr()),
            None::<&IDWriteFontCollection>,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            font_size,
            w!("fr-FR"),
        )?
    };
    // SAFETY : le format vient d'être créé et n'est pas encore partagé.
    unsafe { format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)? };
    Ok(format)
}

/// Nom (en UTF-16, terminé par zéro) de la première police de `FONT_FAMILIES` que Windows connaît ;
/// à défaut, la dernière : DirectWrite choisit alors lui-même une police de remplacement.
fn first_installed_family(dwrite: &IDWriteFactory) -> Vec<u16> {
    let mut collection = None;
    // SAFETY : `collection` vit jusqu'au retour de l'appel.
    let has_collection = unsafe { dwrite.GetSystemFontCollection(&mut collection, false) }.is_ok();
    let names: Vec<Vec<u16>> = FONT_FAMILIES
        .iter()
        .map(|name| name.encode_utf16().chain(Some(0)).collect())
        .collect();
    let installed = collection
        .filter(|_| has_collection)
        .and_then(|collection| {
            names.iter().find(|name| {
                let (mut index, mut exists) = (0, false.into());
                // SAFETY : `name` est terminé par un zéro ; `index` et `exists` vivent jusqu'au retour.
                let found = unsafe {
                    collection.FindFamilyName(PCWSTR(name.as_ptr()), &mut index, &mut exists)
                };
                found.is_ok() && exists.as_bool()
            })
        });
    installed
        .or(names.last())
        .cloned()
        .unwrap_or_else(|| vec![0])
}
