// La table des raccourcis posée dans Windows : ce que le fil des raccourcis sait de la table en vigueur, les
// commandes qu'il reçoit des autres fils, et la pose de chaque raccourci (`RegisterHotKey`) sous son identifiant.

use std::sync::mpsc::Sender;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey,
    UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::features::input::domain::shortcut::{ShortcutAction, ShortcutMap};

/// Une capture jamais close (page perdue) ne laisse pas Wouzz sans raccourci : reprise d'office.
const CAPTURE_LIMIT_MS: u32 = 120_000;

pub(super) enum Command {
    Apply(ShortcutMap, Sender<Result<(), ShortcutAction>>),
    Suspend,
    Resume,
}

/// Ce que le fil sait de la table en vigueur : posée, ou retirée le temps d'une capture.
pub(super) struct Table {
    current: ShortcutMap,
    is_suspended: bool,
    /// Le minuteur de reprise d'office (0 : aucun).
    pub(super) timer: usize,
}

impl Table {
    pub(super) fn new(current: ShortcutMap) -> Self {
        Self {
            current,
            is_suspended: false,
            timer: 0,
        }
    }

    pub(super) fn handle(&mut self, command: Command) {
        match command {
            Command::Apply(next, reply) => {
                let _ = reply.send(self.apply(next));
            }
            Command::Suspend => self.suspend(),
            Command::Resume => self.resume(),
        }
    }

    /// Pose la nouvelle table ; au moindre refus de Windows, repose l'ancienne. Dans les deux cas la
    /// capture, s'il y en avait une, est finie : les raccourcis sont posés.
    fn apply(&mut self, next: ShortcutMap) -> Result<(), ShortcutAction> {
        unregister_all();
        let refused = register_all(&next)
            .into_iter()
            .find_map(|(action, result)| result.err().map(|why| (action, why)));
        self.end_capture();
        let Some((action, why)) = refused else {
            self.current = next;
            return Ok(());
        };
        eprintln!("raccourci refusé par Windows : {why}");
        unregister_all();
        register_all(&self.current);
        Err(action)
    }

    fn suspend(&mut self) {
        if self.is_suspended {
            return;
        }
        unregister_all();
        self.is_suspended = true;
        // SAFETY : minuteur du fil, sans fenêtre ; son numéro est rendu par Windows.
        self.timer = unsafe { SetTimer(None, 0, CAPTURE_LIMIT_MS, None) };
    }

    pub(super) fn resume(&mut self) {
        if !self.is_suspended {
            return;
        }
        self.end_capture();
        for (_, result) in register_all(&self.current) {
            if let Err(why) = result {
                eprintln!("raccourci non reposé : {why}");
            }
        }
    }

    pub(super) fn end_capture(&mut self) {
        self.is_suspended = false;
        if self.timer != 0 {
            // SAFETY : minuteur posé par ce fil ; un minuteur déjà parti n'est pas une erreur.
            let _ = unsafe { KillTimer(None, self.timer) };
            self.timer = 0;
        }
    }
}

/// L'identifiant Win32 d'une action : son rang dans `ShortcutAction::ALL`, à partir de 1.
pub(super) fn id_of(action: ShortcutAction) -> i32 {
    let rank = ShortcutAction::ALL
        .iter()
        .position(|other| *other == action)
        .unwrap_or(0);
    rank as i32 + 1
}

pub(super) fn action_of(id: i32) -> Option<ShortcutAction> {
    let rank = usize::try_from(id.checked_sub(1)?).ok()?;
    ShortcutAction::ALL.get(rank).copied()
}

pub(super) fn register_all(table: &ShortcutMap) -> Vec<(ShortcutAction, Result<(), String>)> {
    ShortcutAction::ALL
        .into_iter()
        .map(|action| (action, register(action, table)))
        .collect()
}

pub(super) fn unregister_all() {
    for action in ShortcutAction::ALL {
        // SAFETY : raccourcis posés par ce fil (certains peuvent ne pas exister : l'erreur est sans objet).
        let _ = unsafe { UnregisterHotKey(None, id_of(action)) };
    }
}

fn register(action: ShortcutAction, table: &ShortcutMap) -> Result<(), String> {
    let shortcut = table.get(action);
    let mut flags: HOT_KEY_MODIFIERS = MOD_NOREPEAT;
    for (is_held, flag) in [
        (shortcut.ctrl, MOD_CONTROL),
        (shortcut.alt, MOD_ALT),
        (shortcut.shift, MOD_SHIFT),
        (shortcut.win, MOD_WIN),
    ] {
        if is_held {
            flags |= flag;
        }
    }
    // SAFETY : sans fenêtre (`None`), le raccourci est lié à ce fil, qui le retire à la fin.
    unsafe { RegisterHotKey(None, id_of(action), flags, shortcut.key) }
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_its_own_id_and_is_found_again() {
        for action in ShortcutAction::ALL {
            assert_eq!(action_of(id_of(action)), Some(action));
        }
        assert_eq!(action_of(0), None);
        assert_eq!(action_of(99), None);
    }
}
