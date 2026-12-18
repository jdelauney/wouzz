// La couleur du contour de la bulle caméra : une couleur de la palette des Réglages, ou « Graphite »,
// la couleur d'origine du liseré. Graphite est propre à ce champ : la palette partagée n'a pas de
// couleur sombre, et l'anneau, les clics ou les annotations n'en proposent pas.
// Pur calcul, sans Windows ni disque.

use serde::{Serialize, Serializer};

use super::palette::{PaletteColor, PaletteEntry, palette_entries};

/// Le nom de Graphite, échangé avec la page et écrit dans `settings.json`.
const GRAPHITE_ID: &str = "graphite";
/// `--graphite-900` de la charte (`oklch(0.18 0.006 286)`), la couleur du liseré d'avant les Réglages.
const GRAPHITE_RGB: [u8; 3] = [0x11, 0x11, 0x14];

/// La couleur du contour : Graphite ou une pastille de la palette.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BorderColor {
    #[default]
    Graphite,
    Palette(PaletteColor),
}

impl BorderColor {
    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Graphite => GRAPHITE_ID,
            Self::Palette(color) => color.id(),
        }
    }

    /// Un nom connu (Graphite ou une pastille de la palette) ; sinon `None`.
    pub fn from_id(id: &str) -> Option<Self> {
        if id == GRAPHITE_ID {
            return Some(Self::Graphite);
        }
        PaletteColor::from_id(id).map(Self::Palette)
    }

    /// La valeur affichable (`#rrggbb`), celle que la bulle applique à son contour.
    pub fn hex(self) -> String {
        let [red, green, blue] = match self {
            Self::Graphite => GRAPHITE_RGB,
            Self::Palette(color) => color.rgb(),
        };
        format!("#{red:02x}{green:02x}{blue:02x}")
    }

    /// Les pastilles du contour : Graphite d'abord, puis la palette des Réglages. Le cœur reste la
    /// seule source des noms et des couleurs.
    pub fn entries() -> Vec<PaletteEntry> {
        let graphite = PaletteEntry {
            id: GRAPHITE_ID,
            label: "Graphite",
            hex: Self::Graphite.hex(),
        };
        std::iter::once(graphite).chain(palette_entries()).collect()
    }
}

/// Écrit le nom, comme les couleurs de la palette.
impl Serialize for BorderColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphite_and_every_palette_color_are_known_by_name_and_nothing_else() {
        assert_eq!(
            BorderColor::from_id("graphite"),
            Some(BorderColor::Graphite)
        );
        assert_eq!(
            BorderColor::from_id("blanc"),
            Some(BorderColor::Palette(PaletteColor::Blanc))
        );
        assert_eq!(BorderColor::from_id("kaki"), None);
        assert_eq!(BorderColor::from_id(""), None);
    }

    #[test]
    fn the_border_palette_starts_with_graphite_then_the_shared_palette() {
        let entries = BorderColor::entries();
        assert_eq!(entries.len(), PaletteColor::ALL.len() + 1);
        assert_eq!(
            (entries[0].id, entries[0].hex.as_str()),
            ("graphite", "#111114")
        );
        assert_eq!(entries[1].id, "violet");
        assert_eq!(BorderColor::Palette(PaletteColor::Blanc).hex(), "#f5f5f8");
    }
}
