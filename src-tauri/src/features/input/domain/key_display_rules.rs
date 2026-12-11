// Règles de l'affichage des touches : une touche pressée (code virtuel + modificateurs) donne
// le texte à montrer (« Ctrl + T »), ou rien. Pur calcul, sans Windows : le hook clavier lit la
// touche, ces règles décident, le bandeau affiche seulement ce qu'elles ont laissé passer.
//
// Les types de ce fichier ne dérivent PAS `Debug` : une touche ne doit jamais pouvoir finir dans
// un journal par un `{:?}` ou un `dbg!` (règle de sécurité du projet).

use super::field_state::FieldState;
use super::shortcut::Shortcut;

/// Touches enfoncées au moment de l'appui, telles que le hook les lit (gauche et droite séparées :
/// c'est ainsi qu'on reconnaît AltGr).
#[derive(Clone, Copy, Debug, Default)]
pub struct HeldModifiers {
    pub left_ctrl: bool,
    pub right_ctrl: bool,
    pub left_alt: bool,
    pub right_alt: bool,
    pub shift: bool,
    pub win: bool,
}

/// Modificateurs qui comptent pour un raccourci, AltGr déjà retiré.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    /// Sous Windows, AltGr = Ctrl gauche + Alt droit : c'est de la frappe ordinaire (€, @, #),
    /// ni l'un ni l'autre ne compte alors comme modificateur.
    pub fn from_held(held: &HeldModifiers) -> Self {
        let is_alt_gr = held.left_ctrl && held.right_alt;
        Self {
            ctrl: held.right_ctrl || (held.left_ctrl && !is_alt_gr),
            alt: held.left_alt || (held.right_alt && !is_alt_gr),
            shift: held.shift,
            win: held.win,
        }
    }

    /// Ctrl, Alt ou Win : ce qui fait d'une lettre un raccourci (Maj seul fait une majuscule).
    fn has_command(&self) -> bool {
        self.ctrl || self.alt || self.win
    }

    fn any(&self) -> bool {
        self.has_command() || self.shift
    }

    /// « Ctrl + Alt + Maj + Win + » dans cet ordre, vide sans modificateur.
    fn prefix(&self) -> String {
        [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Maj"),
            (self.win, "Win"),
        ]
        .into_iter()
        .filter(|(is_held, _)| *is_held)
        .map(|(_, label)| format!("{label} + "))
        .collect()
    }
}

/// Une touche pressée, avant décision.
#[derive(Clone)]
pub struct KeyPress {
    /// Code de touche virtuelle Windows (VK_*).
    pub virtual_key: u32,
    pub modifiers: Modifiers,
    /// Caractère de la touche dans la disposition active du clavier (AZERTY, QWERTY…), sans
    /// modificateur ; `None` si la touche n'en produit pas.
    pub character: Option<char>,
    /// Champ de saisie actif au moment de l'appui : lu avant toute décision.
    pub field: FieldState,
}

/// Une touche pressée, vue pour le texte tapé (option « Afficher aussi la frappe »).
#[derive(Clone)]
pub struct TypingPress {
    pub virtual_key: u32,
    pub modifiers: Modifiers,
    /// Caractère que la touche produit avec ses modificateurs (Maj, AltGr, majuscules verrouillées),
    /// dans la disposition active ; `None` si elle n'en produit pas.
    pub typed: Option<char>,
    /// Champ de saisie actif au moment de l'appui : lu avant toute décision.
    pub field: FieldState,
}

/// Ce qu'une touche change au texte tapé.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypingEdit {
    Char(char),
    /// Retour arrière : retire le dernier caractère affiché.
    Backspace,
    /// Entrée, Échap, Tab ou déplacement du curseur : la ligne est terminée, la suite en commence une autre.
    EndLine,
}

/// Ce que les règles décident pour une touche.
#[derive(Clone, PartialEq, Eq)]
pub enum KeyDecision {
    /// Le texte à montrer, modificateurs compris.
    Show(String),
    Nothing,
}

const VK_BACK: u32 = 0x08;
const VK_TAB: u32 = 0x09;
const VK_RETURN: u32 = 0x0D;
const VK_SHIFT: u32 = 0x10;
const VK_MENU: u32 = 0x12;
const VK_ESCAPE: u32 = 0x1B;
const VK_SPACE: u32 = 0x20;
const VK_DELETE: u32 = 0x2E;
const VK_LWIN: u32 = 0x5B;
const VK_RWIN: u32 = 0x5C;
const VK_F1: u32 = 0x70;
const VK_F12: u32 = 0x7B;
/// Chiffres de la rangée du haut : « 0 » et « 9 ».
const VK_0: u32 = 0x30;
const VK_9: u32 = 0x39;
/// Maj, Ctrl et Alt gauches et droits se suivent de 0xA0 à 0xA5, plus le code générique Ctrl.
const VK_LSHIFT: u32 = 0xA0;
const VK_RMENU: u32 = 0xA5;
const VK_CONTROL: u32 = 0x11;
/// Pavé de navigation : Page préc., Page suiv., Fin, Début, les quatre flèches, Inser.
const NAVIGATION_KEYS: [(u32, &str); 9] = [
    (0x21, "Page précédente"),
    (0x22, "Page suivante"),
    (0x23, "Fin"),
    (0x24, "Début"),
    (0x25, "←"),
    (0x26, "↑"),
    (0x27, "→"),
    (0x28, "↓"),
    (0x2D, "Inser"),
];
/// Chiffres, lettres, pavé numérique, signes de ponctuation : ce que produit la frappe de texte.
const PRINTABLE_RANGES: [(u32, u32); 6] = [
    (0x30, 0x39),
    (0x41, 0x5A),
    (0x60, 0x6F),
    (0xBA, 0xC0),
    (0xDB, 0xDF),
    (0xE2, 0xE2),
];

enum KeyKind {
    Modifier,
    /// Touche qui s'affiche même seule (Entrée, Échap, F1…), avec son nom.
    Special(String),
    /// Touche de déplacement : jamais seule, seulement avec un modificateur.
    Navigation(&'static str),
    /// Frappe de texte : seulement dans un raccourci (Ctrl, Alt ou Win).
    Printable(String),
    Other,
}

/// Règle « fenêtre de contrôle au premier plan » : une touche pressée dans une fenêtre de Wouzz
/// (prompteur, réglages…) n'est jamais montrée, sinon elle sortirait dans la vidéo. Seul l'affichage
/// est coupé : les raccourcis globaux agissent toujours. Sans fenêtre au premier plan (processus 0),
/// rien n'est coupé.
pub fn is_control_window_in_front(foreground_process: u32, own_process: u32) -> bool {
    foreground_process != 0 && foreground_process == own_process
}

/// Les règles de l'affichage des touches (fonction pure, sans état).
pub struct KeyDisplayRules;

impl KeyDisplayRules {
    pub fn decide(press: &KeyPress) -> KeyDecision {
        // Sécurité d'abord : dans un mot de passe, ou un champ au type illisible, rien ne sort,
        // raccourcis et Entrée compris. La décision se prend ici, avant tout envoi au bandeau.
        if !press.field.allows_display() {
            return KeyDecision::Nothing;
        }
        let modifiers = press.modifiers;
        let name = match classify(press) {
            KeyKind::Special(name) => name,
            KeyKind::Navigation(name) if modifiers.any() => name.to_string(),
            KeyKind::Printable(name) if modifiers.has_command() => name,
            _ => return KeyDecision::Nothing,
        };
        KeyDecision::Show(format!("{}{name}", modifiers.prefix()))
    }

    /// Texte tapé : ce que la touche change à la ligne montrée, ou `None`. Même règle de sécurité
    /// que `decide` : dans un mot de passe, ou un champ au type illisible, rien ne sort. Un
    /// raccourci (Ctrl, Alt, Win) n'est pas du texte tapé ; Maj et AltGr, si.
    pub fn decide_typing(press: &TypingPress) -> Option<TypingEdit> {
        if !press.field.allows_display() || press.modifiers.has_command() {
            return None;
        }
        let key = press.virtual_key;
        if is_modifier(key) {
            return None;
        }
        match key {
            VK_BACK => Some(TypingEdit::Backspace),
            VK_RETURN | VK_ESCAPE | VK_TAB => Some(TypingEdit::EndLine),
            _ if NAVIGATION_KEYS.iter().any(|(code, _)| *code == key) => Some(TypingEdit::EndLine),
            _ => press
                .typed
                .filter(|character| !character.is_control())
                .map(TypingEdit::Char),
        }
    }
}

/// « Cette combinaison est un raccourci de Wouzz » : elle égale, modificateurs et touche compris, le
/// raccourci d'une action (`assigned`, lu par le hook). Pur calcul.
pub fn is_wouzz_shortcut(
    modifiers: Modifiers,
    virtual_key: u32,
    assigned: impl IntoIterator<Item = Shortcut>,
) -> bool {
    let pressed = Shortcut {
        ctrl: modifiers.ctrl,
        alt: modifiers.alt,
        shift: modifiers.shift,
        win: modifiers.win,
        key: virtual_key,
    };
    assigned.into_iter().any(|shortcut| shortcut == pressed)
}

fn classify(press: &KeyPress) -> KeyKind {
    let key = press.virtual_key;
    if is_modifier(key) {
        return KeyKind::Modifier;
    }
    if let Some(name) = special_name(key) {
        return KeyKind::Special(name);
    }
    if let Some((_, name)) = NAVIGATION_KEYS.iter().find(|(code, _)| *code == key) {
        return KeyKind::Navigation(name);
    }
    if key == VK_SPACE {
        return KeyKind::Printable("Espace".to_string());
    }
    // Chiffre de la rangée du haut avec Ctrl ou Alt : il s'écrit avec son chiffre, quelle que soit la
    // disposition (sur AZERTY, la touche « 0 » produit « à »). Sans Ctrl ni Alt, la règle d'origine reste.
    if (VK_0..=VK_9).contains(&key)
        && (press.modifiers.ctrl || press.modifiers.alt)
        && let Some(digit) = char::from_digit(key - VK_0, 10)
    {
        return KeyKind::Printable(digit.to_string());
    }
    match press.character {
        Some(character) if is_printable(key) => {
            KeyKind::Printable(character.to_uppercase().collect())
        }
        _ => KeyKind::Other,
    }
}

fn is_modifier(key: u32) -> bool {
    matches!(key, VK_SHIFT | VK_CONTROL | VK_MENU | VK_LWIN | VK_RWIN)
        || (VK_LSHIFT..=VK_RMENU).contains(&key)
}

fn is_printable(key: u32) -> bool {
    PRINTABLE_RANGES
        .iter()
        .any(|(first, last)| (*first..=*last).contains(&key))
}

/// Nom français des touches spéciales qui s'affichent seules.
fn special_name(key: u32) -> Option<String> {
    let name = match key {
        VK_RETURN => "Entrée",
        VK_ESCAPE => "Échap",
        VK_TAB => "Tab",
        VK_BACK => "Retour arrière",
        VK_DELETE => "Suppr",
        VK_F1..=VK_F12 => return Some(format!("F{}", key - VK_F1 + 1)),
        _ => return None,
    };
    Some(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_pressed_in_a_wouzz_window_is_not_shown() {
        assert!(is_control_window_in_front(4242, 4242));
        assert!(!is_control_window_in_front(1000, 4242));
        assert!(!is_control_window_in_front(0, 4242));
    }
    use crate::features::input::domain::shortcut::ShortcutAction;

    #[test]
    fn a_wouzz_shortcut_is_matched_with_its_exact_modifiers() {
        let annotate = ShortcutAction::Annotate.origin();
        let pressed = Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        };
        assert!(is_wouzz_shortcut(pressed, annotate.key, [annotate]));
        // Ctrl + Maj + Alt, ou Ctrl seul : ce n'est pas le raccourci.
        let with_alt = Modifiers {
            alt: true,
            ..pressed
        };
        assert!(!is_wouzz_shortcut(with_alt, annotate.key, [annotate]));
    }
}
