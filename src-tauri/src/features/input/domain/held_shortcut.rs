// Le raccourci qu'on maintient (les annotations), lisible sans verrou par le calque à chaque image :
// la table change sur un autre fil que celui qui lit les touches.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::shortcut::{Shortcut, ShortcutAction};

fn to_bits(shortcut: Shortcut) -> u64 {
    u64::from(shortcut.ctrl)
        | u64::from(shortcut.alt) << 1
        | u64::from(shortcut.shift) << 2
        | u64::from(shortcut.win) << 3
        | u64::from(shortcut.key) << 8
}

fn from_bits(bits: u64) -> Shortcut {
    Shortcut {
        ctrl: bits & 1 != 0,
        alt: bits & 2 != 0,
        shift: bits & 4 != 0,
        win: bits & 8 != 0,
        key: (bits >> 8) as u32,
    }
}

#[derive(Clone, Debug)]
pub struct HeldShortcut(Arc<AtomicU64>);

impl HeldShortcut {
    pub fn new(shortcut: Shortcut) -> Self {
        Self(Arc::new(AtomicU64::new(to_bits(shortcut))))
    }

    pub fn get(&self) -> Shortcut {
        from_bits(self.0.load(Ordering::Relaxed))
    }

    pub fn set(&self, shortcut: Shortcut) {
        self.0.store(to_bits(shortcut), Ordering::Relaxed);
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
        assert_eq!(from_bits(to_bits(shortcut)), shortcut);
    }

    #[test]
    fn held_shortcut_starts_on_the_annotation_origin() {
        assert_eq!(
            HeldShortcut::default().get(),
            ShortcutAction::Annotate.origin()
        );
    }
}
