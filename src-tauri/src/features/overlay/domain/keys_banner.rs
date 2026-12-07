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
use crate::features::input::{FocusConfirmation, FocusStamp, TypingEdit};
use crate::features::settings::domain::appearance::{KeysAppearance, KeysPosition};

/// Taille du texte pour laquelle `BannerMetrics::STANDARD` est écrit (celle du « Tutoriel »).
const STANDARD_TEXT_SIZE: f32 = 26.0;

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

    /// Le bandeau pour un texte de `text_size` pixels : toutes les dimensions suivent la taille du
    /// texte, pour qu'un grand texte tienne encore dans la surface sans être rogné.
    pub fn for_text_size(text_size: u16) -> Self {
        Self::STANDARD.scaled(f32::from(text_size) / STANDARD_TEXT_SIZE)
    }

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

/// La zone utile d'un écran, en pixels de l'écran virtuel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Où le bandeau se range dans sa surface, selon la position choisie : à gauche, à droite ou au centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Align {
    pub fn of(position: KeysPosition) -> Self {
        match position {
            KeysPosition::BottomLeft => Self::Left,
            KeysPosition::BottomRight => Self::Right,
            KeysPosition::BottomCenter | KeysPosition::TopCenter => Self::Center,
        }
    }

    /// Abscisse du bord gauche d'un bandeau de `width` dans une surface de `canvas_width`.
    pub fn left_in(self, canvas_width: f32, width: f32) -> f32 {
        match self {
            Self::Left => 0.0,
            Self::Center => (canvas_width - width) / 2.0,
            Self::Right => canvas_width - width,
        }
    }
}

/// Coin haut gauche où poser la surface (largeur `size.0`, hauteur `size.1`) dans la zone utile `area`,
/// à `margin` pixels du bord le plus proche. Le bandeau est rangé dans sa surface selon `Align::of`.
pub fn surface_corner(
    position: KeysPosition,
    area: ScreenArea,
    size: (i32, i32),
    margin: i32,
) -> (i32, i32) {
    let left = match Align::of(position) {
        Align::Left => area.left + margin,
        Align::Center => area.left + (area.right - area.left - size.0) / 2,
        Align::Right => area.right - margin - size.0,
    };
    let top = match position {
        KeysPosition::TopCenter => area.top + margin,
        _ => area.bottom - margin - size.1,
    };
    (left, top)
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
pub struct KeysBanner {
    shown: VecDeque<ShownShortcut>,
    typed: TypedLine,
    /// Durée d'affichage d'un raccourci (réglage « Affichage des touches »).
    display_duration: Duration,
}

impl Default for KeysBanner {
    fn default() -> Self {
        Self {
            shown: VecDeque::new(),
            typed: TypedLine::default(),
            display_duration: Duration::from_millis(u64::from(
                KeysAppearance::tutorial().duration_ms,
            )),
        }
    }
}

impl KeysBanner {
    /// Applique les réglages : la durée vaut pour les raccourcis montrés à partir de maintenant
    /// (ceux déjà à l'écran gardent leur échéance).
    pub fn apply(&mut self, appearance: &KeysAppearance) {
        self.display_duration = Duration::from_millis(u64::from(appearance.duration_ms));
    }

    /// Ajoute `text` pressé à `pressed_at`. Le même raccourci que le plus récent, encore visible,
    /// n'ajoute pas de pilule : son compteur monte et sa durée repart (Ctrl + Z maintenu).
    pub fn show(&mut self, text: String, pressed_at: Instant) {
        let until = pressed_at + self.display_duration;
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

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: ScreenArea = ScreenArea {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };

    #[test]
    fn bottom_center_is_the_original_place() {
        let corner = surface_corner(KeysPosition::BottomCenter, AREA, (760, 80), 40);
        assert_eq!(corner, ((1920 - 760) / 2, 1040 - 40 - 80));
    }

    #[test]
    fn each_position_sticks_to_its_edge() {
        let size = (760, 80);
        assert_eq!(
            surface_corner(KeysPosition::BottomLeft, AREA, size, 40),
            (40, 920)
        );
        assert_eq!(
            surface_corner(KeysPosition::BottomRight, AREA, size, 40),
            (1920 - 40 - 760, 920)
        );
        assert_eq!(
            surface_corner(KeysPosition::TopCenter, AREA, size, 40),
            (580, 40)
        );
    }

    #[test]
    fn the_pill_is_placed_in_its_surface_toward_the_chosen_side() {
        assert_eq!(
            Align::of(KeysPosition::BottomLeft).left_in(760.0, 200.0),
            0.0
        );
        assert_eq!(
            Align::of(KeysPosition::BottomRight).left_in(760.0, 200.0),
            560.0
        );
        assert_eq!(
            Align::of(KeysPosition::TopCenter).left_in(760.0, 200.0),
            280.0
        );
    }

    #[test]
    fn text_size_scales_the_banner_and_the_tutorial_size_is_the_standard() {
        assert_eq!(BannerMetrics::for_text_size(26), BannerMetrics::STANDARD);
        assert!(
            BannerMetrics::for_text_size(48).canvas_width > BannerMetrics::STANDARD.canvas_width
        );
    }

    #[test]
    fn a_shortcut_stays_for_the_set_duration() {
        let mut banner = KeysBanner::default();
        banner.apply(&KeysAppearance {
            duration_ms: 4000,
            ..KeysAppearance::tutorial()
        });
        let pressed = Instant::now();
        banner.show("Ctrl + C".to_string(), pressed);
        assert!(
            banner
                .text_at(pressed + Duration::from_millis(3999))
                .is_some()
        );
        assert!(
            banner
                .text_at(pressed + Duration::from_millis(4000))
                .is_none()
        );
    }
}
