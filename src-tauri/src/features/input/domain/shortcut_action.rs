// Les actions de Wouzz qui ont un raccourci, avec leur nom dans les Réglages et leur raccourci d'origine.
// Séparé de `shortcut.rs` pour garder chaque fichier court ; `shortcut` la réexporte, rien d'autre ne change.

use serde::{Deserialize, Serialize};

use super::shortcut::Shortcut;

// Touches du pavé de navigation (codes virtuels Windows) : les origines des bulles. Ctrl + Maj + chiffre
// entrait en conflit avec les chiffres 1 à 6 des formes d'annotation ; ces touches-là, avec le pavé, non.
pub(super) const VK_PRIOR: u32 = 0x21; // Page précédente (pavé 9)
pub(super) const VK_NEXT: u32 = 0x22; // Page suivante (pavé 3)
pub(super) const VK_END: u32 = 0x23; // Fin (pavé 1)
pub(super) const VK_HOME: u32 = 0x24; // Début (pavé 7)
pub(super) const VK_INSERT: u32 = 0x2D; // Inser (pavé 0)

/// Les actions de Wouzz qui ont un raccourci. Une énumération fermée et extensible : une action de plus
/// s'ajoute ici, dans `ALL`, et à son point d'appel (`run_action`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutAction {
    Record,
    Spotlight,
    Zoom,
    Annotate,
    /// Les quatre coins de la bulle caméra (US-032), dans l'ordre de lecture.
    BubbleTopLeft,
    BubbleTopRight,
    BubbleBottomLeft,
    BubbleBottomRight,
    /// La webcam sur tout l'écran de la bulle (US-032) : en dernier, pour ne pas changer les identifiants des autres.
    BubbleFullscreen,
    /// Allumer ou éteindre la bulle caméra, comme son interrupteur du panneau (US-032) : en dernier aussi.
    BubbleToggle,
}

impl ShortcutAction {
    /// Toutes les actions, dans l'ordre de la liste des Réglages. Le rang donne l'identifiant Win32 : une
    /// action de plus va à la fin, pour ne pas changer les identifiants des autres.
    pub const ALL: [Self; 10] = [
        Self::Record,
        Self::Spotlight,
        Self::Zoom,
        Self::Annotate,
        Self::BubbleTopLeft,
        Self::BubbleTopRight,
        Self::BubbleBottomLeft,
        Self::BubbleBottomRight,
        Self::BubbleFullscreen,
        Self::BubbleToggle,
    ];

    /// Le nom de l'action dans les Réglages.
    pub fn title(self) -> &'static str {
        match self {
            Self::Record => "Enregistrer ou arrêter",
            Self::Spotlight => "Projecteur",
            Self::Zoom => "Zoom en direct",
            Self::Annotate => "Annoter (maintenir)",
            Self::BubbleTopLeft => "Bulle caméra en haut à gauche",
            Self::BubbleTopRight => "Bulle caméra en haut à droite",
            Self::BubbleBottomLeft => "Bulle caméra en bas à gauche",
            Self::BubbleBottomRight => "Bulle caméra en bas à droite",
            Self::BubbleFullscreen => "Bulle caméra en plein écran",
            Self::BubbleToggle => "Bulle caméra",
        }
    }

    /// Le raccourci d'origine, celui des specs des actions (US-004, 008, 009, 010, 032) : Ctrl + Maj + une
    /// touche (R, S, G, D ; C pour la bulle ; pour les coins de la bulle, Début, Page préc., Fin, Page suiv.,
    /// et Inser pour le plein écran : les touches du pavé numérique, sans conflit avec 1 à 6).
    pub fn origin(self) -> Shortcut {
        let key = match self {
            Self::Record => 0x52,    // R
            Self::Spotlight => 0x53, // S
            Self::Zoom => 0x47,      // G
            Self::Annotate => 0x44,  // D
            Self::BubbleTopLeft => VK_HOME,
            Self::BubbleTopRight => VK_PRIOR,
            Self::BubbleBottomLeft => VK_END,
            Self::BubbleBottomRight => VK_NEXT,
            Self::BubbleFullscreen => VK_INSERT,
            Self::BubbleToggle => 0x43, // C
        };
        ctrl_shift(key)
    }

    /// L'origine de la version précédente des actions de la bulle (Ctrl + Maj + 1 à 4, 0). Un fichier de
    /// réglages qui la garde pour une de ces actions est lu comme l'origine actuelle (voir `shortcut.rs`).
    pub fn previous_origin(self) -> Option<Shortcut> {
        let key = match self {
            Self::BubbleTopLeft => 0x31,     // 1
            Self::BubbleTopRight => 0x32,    // 2
            Self::BubbleBottomLeft => 0x33,  // 3
            Self::BubbleBottomRight => 0x34, // 4
            Self::BubbleFullscreen => 0x30,  // 0
            _ => return None,
        };
        Some(ctrl_shift(key))
    }
}

/// Ctrl + Maj + une touche : la forme de tous les raccourcis d'origine.
fn ctrl_shift(key: u32) -> Shortcut {
    Shortcut {
        ctrl: true,
        alt: false,
        shift: true,
        win: false,
        key,
    }
}
