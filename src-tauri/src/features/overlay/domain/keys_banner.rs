// Bandeau de l'affichage des touches : quel raccourci montrer à un instant donné, et l'allure du
// bandeau (`docs/design.md` § 5 principe 3, § 7 et § 9). Pur calcul, sans Windows, horloge passée
// en paramètre. Ici un raccourci à la fois, remplacé par le suivant ; la file et « ×n » viendront
// avec l'enchaînement des raccourcis.
//
// Pas de `Debug` sur le bandeau : il garde un texte de touche, qui ne doit jamais finir dans un journal.

use std::time::{Duration, Instant};

use super::ring::Color;

/// Durée d'affichage d'un raccourci (« environ deux secondes »).
const DISPLAY_DURATION: Duration = Duration::from_secs(2);

/// `--graphite-50` : le texte, clair sur le fond sombre du bandeau.
pub const TEXT_COLOR: Color = Color {
    red: 0xf5,
    green: 0xf5,
    blue: 0xf8,
};
/// `--graphite-900` : le fond du bandeau.
pub const FILL_COLOR: Color = Color {
    red: 0x11,
    green: 0x11,
    blue: 0x14,
};
/// `--violet-500` : le filet du bandeau, comme l'anneau (effet actif).
pub const BORDER_COLOR: Color = Color {
    red: 0xb8,
    green: 0x5d,
    blue: 0xf1,
};
/// `--graphite-950` : le liseré sombre qui garde le bandeau lisible sur fond sombre.
pub const OUTLINE_COLOR: Color = Color {
    red: 0x09,
    green: 0x09,
    blue: 0x0b,
};
/// Police de secours mono de `docs/design.md` § 7 : IBM Plex Mono n'est pas disponible dans le calque.
pub const FONT_FAMILIES: [&str; 2] = ["Consolas", "Cascadia Mono"];

/// Dimensions du bandeau, en pixels d'un écran à 100 % d'échelle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BannerMetrics {
    pub font_size: f32,
    /// Espace entre le texte et le bord du fond, à gauche et à droite.
    pub padding_x: f32,
    /// Espace entre le texte et le bord du fond, en haut et en bas.
    pub padding_y: f32,
    pub border_width: f32,
    pub outline_width: f32,
    /// Distance entre le bandeau et le bas de la zone utile de l'écran.
    pub bottom_margin: f32,
    /// Surface fixe où le bandeau se centre : assez large pour le raccourci le plus long.
    pub canvas_width: f32,
    pub canvas_height: f32,
}

impl BannerMetrics {
    pub const STANDARD: Self = Self {
        font_size: 26.0,
        padding_x: 24.0,
        padding_y: 12.0,
        border_width: 2.0,
        outline_width: 2.0,
        bottom_margin: 40.0,
        canvas_width: 760.0,
        canvas_height: 80.0,
    };

    /// Mêmes proportions sur un écran d'une autre échelle (150 % : `scaled(1.5)`).
    pub fn scaled(&self, factor: f32) -> Self {
        Self {
            font_size: self.font_size * factor,
            padding_x: self.padding_x * factor,
            padding_y: self.padding_y * factor,
            border_width: self.border_width * factor,
            outline_width: self.outline_width * factor,
            bottom_margin: self.bottom_margin * factor,
            canvas_width: self.canvas_width * factor,
            canvas_height: self.canvas_height * factor,
        }
    }
}

struct ShownShortcut {
    text: String,
    until: Instant,
}

/// Le raccourci à montrer : le dernier reçu, jusqu'à la fin de sa durée.
#[derive(Default)]
pub struct KeysBanner {
    shown: Option<ShownShortcut>,
}

impl KeysBanner {
    /// Montre `text` à partir de `pressed_at`, à la place du raccourci en cours.
    pub fn show(&mut self, text: String, pressed_at: Instant) {
        self.shown = Some(ShownShortcut {
            text,
            until: pressed_at + DISPLAY_DURATION,
        });
    }

    /// Texte à montrer à l'instant `now`, `None` quand il est temps de s'effacer.
    pub fn text_at(&self, now: Instant) -> Option<&str> {
        self.shown
            .as_ref()
            .filter(|shortcut| now < shortcut.until)
            .map(|shortcut| shortcut.text.as_str())
    }

    /// Oublie le raccourci en cours (effets coupés).
    pub fn clear(&mut self) {
        self.shown = None;
    }
}
