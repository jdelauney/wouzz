// Les raccourcis clavier de Wouzz que le créateur peut changer : une action, son raccourci (modificateurs
// et code de touche virtuel), et la table « une action, un raccourci ». Tout ce qui vient de la page ou du
// fichier de réglages est contrôlé ici (liste blanche) : la page ne fait que répéter le message.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Deserializer, Serialize};

const KEY_0: u32 = 0x30;
const KEY_9: u32 = 0x39;
const KEY_A: u32 = 0x41;
const KEY_Z: u32 = 0x5A;
const KEY_F1: u32 = 0x70;
const KEY_F5: u32 = 0x74;
const KEY_F12: u32 = 0x7B;
const KEY_F24: u32 = 0x87;

/// Les actions de Wouzz qui ont un raccourci. Une énumération fermée et extensible : une action de plus
/// (US-031) s'ajoute ici, dans `ALL`, et à son point d'appel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutAction {
    Record,
    Spotlight,
    Zoom,
    Annotate,
}

impl ShortcutAction {
    /// Toutes les actions, dans l'ordre de la liste des Réglages.
    pub const ALL: [Self; 4] = [Self::Record, Self::Spotlight, Self::Zoom, Self::Annotate];

    /// Le nom de l'action dans les Réglages.
    pub fn title(self) -> &'static str {
        match self {
            Self::Record => "Enregistrer ou arrêter",
            Self::Spotlight => "Projecteur",
            Self::Zoom => "Zoom en direct",
            Self::Annotate => "Annoter (maintenir)",
        }
    }

    /// Le raccourci d'origine, celui des specs des actions (US-004, 008, 009, 010).
    pub fn origin(self) -> Shortcut {
        let key = match self {
            Self::Record => 0x52,    // R
            Self::Spotlight => 0x53, // S
            Self::Zoom => 0x47,      // G
            Self::Annotate => 0x44,  // D
        };
        Shortcut {
            ctrl: true,
            alt: false,
            shift: true,
            win: false,
            key,
        }
    }
}

/// Pourquoi un raccourci est refusé. Le message est en clair, sans détail technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutError {
    /// La touche n'est ni une lettre, ni un chiffre, ni une touche F.
    KeyNotAllowed,
    /// Une lettre, un chiffre ou une touche F sans Ctrl ni Alt (hors F5 à F12 seule).
    NeedsCtrlOrAlt,
    /// Déjà attribué à une autre action de Wouzz.
    TakenBy(ShortcutAction),
}

impl ShortcutError {
    pub fn message(self) -> String {
        match self {
            Self::KeyNotAllowed => "Cette touche ne peut pas servir de raccourci. Choisissez une lettre, un chiffre ou une touche F.".to_string(),
            Self::NeedsCtrlOrAlt => "Ajoutez Ctrl ou Alt à cette touche.".to_string(),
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
    /// Le raccourci s'il est accepté : une lettre, un chiffre ou une touche F, avec au moins Ctrl ou Alt ;
    /// ou une touche F5 à F12 seule. Échap, Entrée, Tab, Suppr et toute autre touche sont refusés.
    pub fn checked(self) -> Result<Self, ShortcutError> {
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

    fn to_bits(self) -> u64 {
        u64::from(self.ctrl)
            | u64::from(self.alt) << 1
            | u64::from(self.shift) << 2
            | u64::from(self.win) << 3
            | u64::from(self.key) << 8
    }

    fn from_bits(bits: u64) -> Self {
        Self {
            ctrl: bits & 1 != 0,
            alt: bits & 2 != 0,
            shift: bits & 4 != 0,
            win: bits & 8 != 0,
            key: (bits >> 8) as u32,
        }
    }
}

fn is_allowed_key(key: u32) -> bool {
    (KEY_0..=KEY_9).contains(&key)
        || (KEY_A..=KEY_Z).contains(&key)
        || (KEY_F1..=KEY_F24).contains(&key)
}

fn key_name(key: u32) -> String {
    match key {
        KEY_F1..=KEY_F24 => format!("F{}", key - KEY_F1 + 1),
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

    /// Lecture sans confiance : chaque action est lue seule ; un raccourci absent, mal formé, refusé
    /// ou en double fait reprendre l'origine pour cette action, sans toucher aux autres.
    pub fn from_untrusted(value: &serde_json::Value) -> Self {
        let mut map = Self::default();
        let Some(entries) = value.as_object() else {
            return map;
        };
        for action in ShortcutAction::ALL {
            let name = serde_json::to_value(action).ok();
            let entry = name
                .as_ref()
                .and_then(|name| name.as_str())
                .and_then(|name| entries.get(name));
            let shortcut =
                entry.and_then(|entry| serde_json::from_value::<Shortcut>(entry.clone()).ok());
            if let Some(next) = shortcut.and_then(|shortcut| map.with(action, shortcut).ok()) {
                map = next;
            }
        }
        map
    }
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

/// Le raccourci qu'on maintient (les annotations), lisible sans verrou par le calque à chaque image :
/// la table change sur un autre fil que celui qui lit les touches.
#[derive(Clone, Debug)]
pub struct HeldShortcut(Arc<AtomicU64>);

impl HeldShortcut {
    pub fn new(shortcut: Shortcut) -> Self {
        Self(Arc::new(AtomicU64::new(shortcut.to_bits())))
    }

    pub fn get(&self) -> Shortcut {
        Shortcut::from_bits(self.0.load(Ordering::Relaxed))
    }

    pub fn set(&self, shortcut: Shortcut) {
        self.0.store(shortcut.to_bits(), Ordering::Relaxed);
    }
}

impl Default for HeldShortcut {
    /// Avant la lecture des réglages : le raccourci d'origine des annotations.
    fn default() -> Self {
        Self::new(ShortcutAction::Annotate.origin())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_keep_every_modifier_and_the_key() {
        let shortcut = Shortcut {
            ctrl: true,
            alt: true,
            shift: false,
            win: true,
            key: 0x87,
        };
        assert_eq!(Shortcut::from_bits(shortcut.to_bits()), shortcut);
    }

    #[test]
    fn held_shortcut_starts_on_the_annotation_origin() {
        assert_eq!(
            HeldShortcut::default().get(),
            ShortcutAction::Annotate.origin()
        );
    }
}
