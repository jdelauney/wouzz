// La palette fixe des pastilles de couleur : les couleurs proposées à la page, leur nom écrit dans
// `settings.json` et leurs valeurs RVB. Pur calcul, sans Windows ni disque.

use serde::{Deserialize, Serialize};

/// Une des couleurs de la palette fixe : chacune reste lisible sur fond clair comme sombre grâce au
/// liseré sombre de l'anneau. Le nom écrit dans `settings.json` est celui de `id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaletteColor {
    Violet,
    Indigo,
    Bleu,
    Cyan,
    Vert,
    Jaune,
    Ambre,
    Orange,
    Rouge,
    Rose,
    Blanc,
}

impl PaletteColor {
    /// Les pastilles, dans l'ordre où la page les montre.
    pub const ALL: [Self; 11] = [
        Self::Violet,
        Self::Indigo,
        Self::Bleu,
        Self::Cyan,
        Self::Vert,
        Self::Jaune,
        Self::Ambre,
        Self::Orange,
        Self::Rouge,
        Self::Rose,
        Self::Blanc,
    ];

    /// Le nom échangé avec la page et écrit dans le fichier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::Indigo => "indigo",
            Self::Bleu => "bleu",
            Self::Cyan => "cyan",
            Self::Vert => "vert",
            Self::Jaune => "jaune",
            Self::Ambre => "ambre",
            Self::Orange => "orange",
            Self::Rouge => "rouge",
            Self::Rose => "rose",
            Self::Blanc => "blanc",
        }
    }

    /// Le nom montré à la personne (nom accessible de la pastille).
    pub fn label(self) -> &'static str {
        match self {
            Self::Violet => "Violet",
            Self::Indigo => "Indigo",
            Self::Bleu => "Bleu",
            Self::Cyan => "Cyan",
            Self::Vert => "Vert",
            Self::Jaune => "Jaune",
            Self::Ambre => "Ambre",
            Self::Orange => "Orange",
            Self::Rouge => "Rouge",
            Self::Rose => "Rose",
            Self::Blanc => "Blanc",
        }
    }

    /// Rouge, vert, bleu. Le violet est `--violet-500` de `docs/design.md`, couleur d'origine de l'anneau.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Violet => [0xb8, 0x5d, 0xf1],
            Self::Indigo => [0x63, 0x66, 0xf1],
            Self::Bleu => [0x3b, 0x82, 0xf6],
            Self::Cyan => [0x22, 0xd3, 0xee],
            Self::Vert => [0x3e, 0xab, 0x5e],
            Self::Jaune => [0xfa, 0xcc, 0x15],
            // `--ambre-500` de `docs/design.md` : la couleur d'origine de l'onde du clic droit.
            Self::Ambre => [0xe8, 0xa1, 0x27],
            Self::Orange => [0xf9, 0x73, 0x16],
            Self::Rouge => [0xe9, 0x50, 0x4d],
            Self::Rose => [0xec, 0x48, 0x99],
            Self::Blanc => [0xf5, 0xf5, 0xf8],
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|color| color.id() == id)
    }
}

/// Une pastille telle que la page la reçoit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaletteEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub hex: String,
}

/// La palette fixe, envoyée à la page : le cœur reste la seule source des couleurs.
pub fn palette_entries() -> Vec<PaletteEntry> {
    PaletteColor::ALL
        .into_iter()
        .map(|color| {
            let [red, green, blue] = color.rgb();
            PaletteEntry {
                id: color.id(),
                label: color.label(),
                hex: format!("#{red:02x}{green:02x}{blue:02x}"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_ids_match_the_names_written_in_the_file() {
        for color in PaletteColor::ALL {
            let written = serde_json::to_string(&color).unwrap();
            assert_eq!(written, format!("\"{}\"", color.id()));
            assert_eq!(PaletteColor::from_id(color.id()), Some(color));
        }
        assert_eq!(palette_entries().len(), PaletteColor::ALL.len());
    }
}
