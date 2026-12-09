// Les raccourcis clavier de Wouzz que le créateur peut changer : une action, son raccourci (modificateurs
// et code de touche virtuel), et la table « une action, un raccourci ». Tout ce qui vient de la page ou du
// fichier de réglages est contrôlé ici (liste blanche) : la page ne fait que répéter le message.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::reserved_shortcuts::is_reserved;
use super::shortcut_action::{VK_END, VK_HOME, VK_INSERT, VK_NEXT, VK_PRIOR};

pub use super::held_shortcut::HeldShortcut;
pub use super::shortcut_action::ShortcutAction;

const KEY_0: u32 = 0x30;
const KEY_9: u32 = 0x39;
const KEY_A: u32 = 0x41;
const KEY_Z: u32 = 0x5A;
const KEY_NUMPAD0: u32 = 0x60;
const KEY_NUMPAD9: u32 = 0x69;
const KEY_F1: u32 = 0x70;
const KEY_F5: u32 = 0x74;
const KEY_F12: u32 = 0x7B;
const KEY_F24: u32 = 0x87;
/// Les touches de navigation admises (bloc Début/Fin, anciennes origines des bulles), en plus des lettres,
/// chiffres et touches du pavé numérique.
const NAVIGATION_KEYS: [u32; 5] = [VK_PRIOR, VK_NEXT, VK_END, VK_HOME, VK_INSERT];

/// Pourquoi un raccourci est refusé. Le message est en clair, sans détail technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutError {
    /// La touche n'est ni une lettre, ni un chiffre, ni une touche F.
    KeyNotAllowed,
    /// Une lettre, un chiffre ou une touche F sans Ctrl ni Alt (hors F5 à F11 seule).
    NeedsCtrlOrAlt,
    /// Une combinaison que Windows garde pour lui (Win + L, Alt + Tab, F12 seule…).
    ReservedByWindows,
    /// Déjà attribué à une autre action de Wouzz.
    TakenBy(ShortcutAction),
}

impl ShortcutError {
    pub fn message(self) -> String {
        match self {
            Self::KeyNotAllowed => "Cette touche ne peut pas servir de raccourci. Choisissez une lettre, un chiffre, une touche F, une touche du pavé numérique ou une touche Début, Fin, Page préc., Page suiv., Inser.".to_string(),
            Self::NeedsCtrlOrAlt => "Ajoutez Ctrl ou Alt à cette touche.".to_string(),
            Self::ReservedByWindows => "Ce raccourci est réservé par Windows.".to_string(),
            Self::TakenBy(action) => {
                format!("Ce raccourci est déjà pris par « {} ».", action.title())
            }
        }
    }
}

/// Un raccourci : les modificateurs pressés et le code de touche virtuel (Windows) de la touche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub win: bool,
    pub key: u32,
}

impl Shortcut {
    /// Le raccourci s'il est accepté : une lettre, un chiffre, une touche F, une touche du pavé numérique ou une
    /// touche de navigation (Début, Fin, Page préc., Page suiv., Inser), avec au moins Ctrl ou Alt ; ou une touche
    /// F5 à F11 seule, hors combinaisons réservées par Windows (F12 seule l'est). Échap, Entrée, Tab, Suppr et
    /// toute autre touche sont refusés.
    pub fn checked(self) -> Result<Self, ShortcutError> {
        // Les réservées d'abord : Win + L ou Alt + Tab doivent dire « réservé », pas « touche non permise ».
        if is_reserved(self) {
            return Err(ShortcutError::ReservedByWindows);
        }
        if !is_allowed_key(self.key) {
            return Err(ShortcutError::KeyNotAllowed);
        }
        let is_alone = !(self.ctrl || self.alt || self.shift || self.win);
        let is_lone_function_key = is_alone && (KEY_F5..=KEY_F12).contains(&self.key);
        if self.ctrl || self.alt || is_lone_function_key {
            Ok(self)
        } else {
            Err(ShortcutError::NeedsCtrlOrAlt)
        }
    }

    /// Le libellé affiché partout, par exemple « Ctrl + Alt + Z » (Ctrl, Alt, Maj, Win, puis la touche).
    pub fn label(self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for (is_held, name) in [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Maj"),
            (self.win, "Win"),
        ] {
            if is_held {
                parts.push(name.to_string());
            }
        }
        parts.push(key_name(self.key));
        parts.join(" + ")
    }
}

fn is_allowed_key(key: u32) -> bool {
    (KEY_0..=KEY_9).contains(&key)
        || (KEY_A..=KEY_Z).contains(&key)
        || (KEY_F1..=KEY_F24).contains(&key)
        || (KEY_NUMPAD0..=KEY_NUMPAD9).contains(&key)
        || NAVIGATION_KEYS.contains(&key)
}

/// Le nom affiché de la touche, en français (Réglages, notifications, info-bulles).
fn key_name(key: u32) -> String {
    match key {
        KEY_F1..=KEY_F24 => format!("F{}", key - KEY_F1 + 1),
        KEY_NUMPAD0..=KEY_NUMPAD9 => format!("Pavé {}", key - KEY_NUMPAD0),
        VK_HOME => "Début".to_string(),
        VK_END => "Fin".to_string(),
        VK_PRIOR => "Page préc.".to_string(),
        VK_NEXT => "Page suiv.".to_string(),
        VK_INSERT => "Inser".to_string(),
        _ => char::from_u32(key).map_or_else(String::new, |letter| letter.to_string()),
    }
}

/// Les raccourcis du créateur : seuls ceux qui diffèrent de l'origine sont gardés (dans le fichier de
/// réglages), les autres actions gardent leur raccourci d'origine. Un raccourci n'est jamais
/// attribué à deux actions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShortcutMap {
    chosen: BTreeMap<ShortcutAction, Shortcut>,
}

impl ShortcutMap {
    /// Le raccourci en vigueur de l'action.
    pub fn get(&self, action: ShortcutAction) -> Shortcut {
        self.chosen
            .get(&action)
            .copied()
            .unwrap_or_else(|| action.origin())
    }

    /// Aucune action n'a quitté son raccourci d'origine : rien à écrire dans le fichier.
    pub fn is_default(&self) -> bool {
        self.chosen.is_empty()
    }

    /// L'autre action qui porte déjà ce raccourci, s'il y en a une.
    fn holder_other_than(
        &self,
        action: ShortcutAction,
        shortcut: Shortcut,
    ) -> Option<ShortcutAction> {
        ShortcutAction::ALL
            .into_iter()
            .find(|other| *other != action && self.get(*other) == shortcut)
    }

    /// La table avec ce raccourci pour cette action, ou la raison du refus (table inchangée).
    pub fn with(&self, action: ShortcutAction, shortcut: Shortcut) -> Result<Self, ShortcutError> {
        let shortcut = shortcut.checked()?;
        if let Some(holder) = self.holder_other_than(action, shortcut) {
            return Err(ShortcutError::TakenBy(holder));
        }
        let mut next = self.clone();
        if shortcut == action.origin() {
            next.chosen.remove(&action);
        } else {
            next.chosen.insert(action, shortcut);
        }
        Ok(next)
    }

    /// « Rétablir » : la table avec le raccourci d'origine de l'action, ou le refus si une autre action de
    /// Wouzz le porte maintenant (table inchangée).
    pub fn restore(&self, action: ShortcutAction) -> Result<Self, ShortcutError> {
        self.with(action, action.origin())
    }

    /// Lecture sans confiance : chaque entrée est lue seule (absente, mal formée ou refusée, elle donne
    /// l'origine). Puis une action dont le raccourci tombe sur celui d'une autre repasse à l'origine ;
    /// l'ordre des entrées dans le fichier ne compte pas.
    pub fn from_untrusted(value: &serde_json::Value) -> Self {
        let Some(entries) = value.as_object() else {
            return Self::default();
        };
        let mut chosen = BTreeMap::new();
        for action in ShortcutAction::ALL {
            if let Some(shortcut) = read_entry(entries, action) {
                chosen.insert(action, shortcut);
            }
        }
        let mut clashing = clashing_choices(&chosen);
        while !clashing.is_empty() {
            for action in clashing {
                chosen.remove(&action);
            }
            clashing = clashing_choices(&chosen);
        }
        Self { chosen }
    }
}

/// Le choix d'une action dans le fichier, s'il est valide et différent de l'origine. Une ancienne origine
/// d'une action de la bulle (Ctrl + Maj + 1 à 4, 0, ou Début, Page préc., Fin, Page suiv., Inser) n'est pas
/// un choix : elle repasse à la nouvelle origine.
fn read_entry(
    entries: &serde_json::Map<String, serde_json::Value>,
    action: ShortcutAction,
) -> Option<Shortcut> {
    let name = serde_json::to_value(action).ok()?;
    let entry = entries.get(name.as_str()?)?;
    let shortcut = serde_json::from_value::<Shortcut>(entry.clone())
        .ok()?
        .checked()
        .ok()?;
    let is_origin = shortcut == action.origin() || action.previous_origins().contains(&shortcut);
    (!is_origin).then_some(shortcut)
}

/// Les actions qui ont un choix et dont le raccourci final (choix, ou origine) est aussi celui d'une autre action.
fn clashing_choices(chosen: &BTreeMap<ShortcutAction, Shortcut>) -> Vec<ShortcutAction> {
    let effective = |action: ShortcutAction| {
        chosen
            .get(&action)
            .copied()
            .unwrap_or_else(|| action.origin())
    };
    ShortcutAction::ALL
        .into_iter()
        .filter(|action| chosen.contains_key(action))
        .filter(|action| {
            ShortcutAction::ALL
                .into_iter()
                .any(|other| other != *action && effective(other) == effective(*action))
        })
        .collect()
}

impl Serialize for ShortcutMap {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.chosen.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ShortcutMap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        Ok(Self::from_untrusted(&value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_row_digits_are_named_by_their_digit_whatever_the_layout() {
        // Le nom vient du code de touche (0x30 à 0x39), jamais du caractère de la disposition (« à » sur AZERTY).
        for digit in 0..=9u32 {
            let shortcut = Shortcut {
                ctrl: true,
                alt: false,
                shift: true,
                win: false,
                key: KEY_0 + digit,
            };
            assert_eq!(shortcut.label(), format!("Ctrl + Maj + {digit}"));
        }
    }
}
