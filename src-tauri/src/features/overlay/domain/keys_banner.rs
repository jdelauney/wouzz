// Bandeau de l'affichage des touches : quel raccourci montrer à un instant donné, et l'allure du
// bandeau (`docs/design.md` § 5 principe 3, § 7 et § 9). Pur calcul, sans Windows, horloge passée
// en paramètre. Les raccourcis enchaînés se suivent sur une même pilule, le plus récent à droite ;
// un même raccourci répété s'écrit « ×n ». Le texte tapé (option « Afficher aussi la frappe »,
// `typed_line`) occupe la même pilule quand aucun raccourci n'est à l'écran : un raccourci le
// remplace le temps de son affichage (deux secondes), puis le texte, s'il vit encore, revient.
//
// Pas de `Debug` sur le bandeau : il garde un texte de touche, qui ne doit jamais finir dans un journal.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::ring::Color;
use super::typed_line::TypedLine;
use crate::features::input::domain::field_state::{FocusConfirmation, FocusStamp};
use crate::features::input::domain::key_display_rules::TypingEdit;

/// Durée d'affichage d'un raccourci (« environ deux secondes »).
const DISPLAY_DURATION: Duration = Duration::from_secs(2);

/// Espace entre deux raccourcis enchaînés sur la même pilule.
const SEPARATOR: &str = "   ";

/// Nombre de caractères au plus sur la pilule : ce que la surface (760 px, police 26 px) porte
/// sans rogner le texte.
const MAX_CHARS: usize = 44;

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

/// Un raccourci à l'écran : son texte, combien de fois il a été pressé d'affilée, et son échéance.
struct ShownShortcut {
    text: String,
    repeats: u32,
    until: Instant,
}

impl ShownShortcut {
    /// Texte affiché : « ×n » seulement à partir de la deuxième pression.
    fn label(&self) -> String {
        if self.repeats >= 2 {
            format!("{} ×{}", self.text, self.repeats)
        } else {
            self.text.clone()
        }
    }
}

/// Les raccourcis à montrer, du plus ancien au plus récent : l'ordre d'arrivée est toujours respecté.
/// Ils tiennent sur une seule pilule, côte à côte, donc sans jamais se chevaucher.
#[derive(Default)]
pub struct KeysBanner {
    shown: VecDeque<ShownShortcut>,
    typed: TypedLine,
}

impl KeysBanner {
    /// Ajoute `text` pressé à `pressed_at`. Le même raccourci que le plus récent, encore visible,
    /// n'ajoute pas de pilule : son compteur monte et sa durée repart (Ctrl + Z maintenu).
    pub fn show(&mut self, text: String, pressed_at: Instant) {
        let until = pressed_at + DISPLAY_DURATION;
        self.drop_expired(pressed_at);
        match self.shown.back_mut() {
            Some(last) if last.text == text => {
                last.repeats = last.repeats.saturating_add(1);
                last.until = until;
            }
            _ => self.shown.push_back(ShownShortcut {
                text,
                repeats: 1,
                until,
            }),
        }
        self.drop_oldest_until_it_fits();
    }

    /// Met une modification du texte tapé en attente de confirmation du champ.
    pub fn show_typing(&mut self, edit: TypingEdit, stamp: FocusStamp, pressed_at: Instant) {
        self.typed.push(edit, stamp, pressed_at);
    }

    /// À appeler à chaque image : fait passer au texte tapé ce que le champ a confirmé.
    pub fn confirm_typing(&mut self, now: Instant, focus: &impl FocusConfirmation) {
        self.typed.confirm_pending(now, focus);
    }

    /// Texte à montrer à l'instant `now`, `None` quand il est temps de s'effacer.
    pub fn text_at(&self, now: Instant) -> Option<String> {
        self.shortcuts_text_at(now)
            .or_else(|| self.typed.text_at(now))
    }

    fn shortcuts_text_at(&self, now: Instant) -> Option<String> {
        let labels: Vec<String> = self
            .shown
            .iter()
            .filter(|shortcut| now < shortcut.until)
            .map(ShownShortcut::label)
            .collect();
        (!labels.is_empty()).then(|| labels.join(SEPARATOR))
    }

    /// Oublie les raccourcis et le texte tapé en cours (effets coupés).
    pub fn clear(&mut self) {
        self.shown.clear();
        self.typed.clear();
    }

    fn drop_expired(&mut self, now: Instant) {
        self.shown.retain(|shortcut| now < shortcut.until);
    }

    /// Le bandeau reste lisible dans sa surface : les plus anciens cèdent la place, jamais le plus récent.
    fn drop_oldest_until_it_fits(&mut self) {
        while self.shown.len() > 1 && self.total_chars() > MAX_CHARS {
            self.shown.pop_front();
        }
    }

    fn total_chars(&self) -> usize {
        let labels: usize = self
            .shown
            .iter()
            .map(|shortcut| shortcut.label().chars().count())
            .sum();
        labels + SEPARATOR.chars().count() * self.shown.len().saturating_sub(1)
    }
}
