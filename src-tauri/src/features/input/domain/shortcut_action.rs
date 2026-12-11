// Les actions de Wouzz qui ont un raccourci, avec leur nom dans les Réglages et leur raccourci d'origine.
// Séparé de `shortcut.rs` pour garder chaque fichier court ; `shortcut` la réexporte, rien d'autre ne change.

use serde::{Deserialize, Serialize};

use super::shortcut::Shortcut;

// Touches du pavé numérique (codes virtuels Windows, NumLock allumé) : les origines des bulles et de la lecture du prompteur, avec Ctrl + Alt.
// Avec Maj, Windows envoie un faux relâchement de Maj avant la touche du pavé : Ctrl + Maj ne marchait donc pas.
pub(super) const VK_NUMPAD0: u32 = 0x60;
pub(super) const VK_NUMPAD1: u32 = 0x61;
pub(super) const VK_NUMPAD3: u32 = 0x63;
pub(super) const VK_NUMPAD5: u32 = 0x65;
pub(super) const VK_NUMPAD7: u32 = 0x67;
pub(super) const VK_NUMPAD9: u32 = 0x69;
// Anciennes origines des bulles (Début, Page préc., Fin, Page suiv., Inser) : lues encore, puis remplacées.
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
    /// Lire ou mettre en pause le texte du prompteur (US-036) : en dernier aussi.
    PrompterPlayPause,
    /// Revenir au début du texte du prompteur (US-036) : en dernier aussi.
    PrompterRestart,
}

impl ShortcutAction {
    /// Toutes les actions, dans l'ordre de la liste des Réglages. Le rang donne l'identifiant Win32 : une
    /// action de plus va à la fin, pour ne pas changer les identifiants des autres.
    pub const ALL: [Self; 12] = [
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
        Self::PrompterPlayPause,
        Self::PrompterRestart,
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
            Self::PrompterPlayPause => "Prompteur : lire ou mettre en pause",
            Self::PrompterRestart => "Prompteur : revenir au début",
        }
    }

    /// Le raccourci d'origine, celui des specs des actions (US-004, 008, 009, 010, 032, 036) : Ctrl + Maj + une
    /// touche (R, S, G, D ; C pour la bulle). Les quatre coins et le plein écran de la bulle, et la lecture du prompteur,
    /// sont sur le pavé numérique avec Ctrl + Alt, et le retour au début du prompteur sur Début avec Ctrl + Alt : Ctrl + Maj ne marche pas avec le pavé (faux relâchement de Maj de Windows).
    pub fn origin(self) -> Shortcut {
        let key = match self {
            Self::Record => 0x52,    // R
            Self::Spotlight => 0x53, // S
            Self::Zoom => 0x47,      // G
            Self::Annotate => 0x44,  // D
            Self::BubbleTopLeft => VK_NUMPAD7,
            Self::BubbleTopRight => VK_NUMPAD9,
            Self::BubbleBottomLeft => VK_NUMPAD1,
            Self::BubbleBottomRight => VK_NUMPAD3,
            Self::BubbleFullscreen => VK_NUMPAD0,
            Self::BubbleToggle => 0x43, // C
            Self::PrompterPlayPause => VK_NUMPAD5,
            Self::PrompterRestart => VK_HOME,
        };
        if self.is_ctrl_alt_action() {
            ctrl_alt(key)
        } else {
            ctrl_shift(key)
        }
    }

    /// Les coins et le plein écran de la bulle, et le prompteur : leur origine prend Ctrl + Alt (pavé numérique, ou Début).
    fn is_ctrl_alt_action(self) -> bool {
        matches!(
            self,
            Self::BubbleTopLeft
                | Self::BubbleTopRight
                | Self::BubbleBottomLeft
                | Self::BubbleBottomRight
                | Self::BubbleFullscreen
                | Self::PrompterPlayPause
                | Self::PrompterRestart
        )
    }

    /// Les origines des versions précédentes des actions de la bulle : Ctrl + Maj avec 1 à 4 et 0, puis Ctrl + Maj
    /// avec Début, Page préc., Fin, Page suiv. et Inser. Un fichier de réglages qui les garde pour une de ces
    /// actions est lu comme l'origine actuelle (voir `shortcut.rs`). Aucune pour les autres actions.
    pub fn previous_origins(self) -> Vec<Shortcut> {
        let (digit, navigation) = match self {
            Self::BubbleTopLeft => (0x31, VK_HOME),
            Self::BubbleTopRight => (0x32, VK_PRIOR),
            Self::BubbleBottomLeft => (0x33, VK_END),
            Self::BubbleBottomRight => (0x34, VK_NEXT),
            Self::BubbleFullscreen => (0x30, VK_INSERT),
            _ => return Vec::new(),
        };
        vec![ctrl_shift(digit), ctrl_shift(navigation)]
    }
}

/// Ctrl + Maj + une touche : la forme des raccourcis d'origine (sauf ceux du pavé numérique).
fn ctrl_shift(key: u32) -> Shortcut {
    Shortcut {
        ctrl: true,
        alt: false,
        shift: true,
        win: false,
        key,
    }
}

/// Ctrl + Alt + une touche : la forme des raccourcis d'origine du pavé numérique et du prompteur.
fn ctrl_alt(key: u32) -> Shortcut {
    Shortcut {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key,
    }
}
