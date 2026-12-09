// La table des raccourcis posée dans Windows : ce que le fil des raccourcis sait de la table en vigueur, les
// commandes qu'il reçoit des autres fils, et la pose de chaque raccourci (`RegisterHotKey`) sous son identifiant.

use std::sync::{LazyLock, mpsc::Sender};

use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey,
    UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::features::input::domain::shortcut::{HeldShortcut, ShortcutAction, ShortcutMap};

/// Une capture jamais close (page perdue) ne laisse pas Wouzz sans raccourci : reprise d'office.
const CAPTURE_LIMIT_MS: u32 = 120_000;

pub(super) enum Command {
    Apply(
        ShortcutMap,
        Sender<Result<Vec<ShortcutAction>, ShortcutAction>>,
    ),
    Suspend,
    Resume,
}

/// Ce que le fil sait de la table en vigueur : posée, ou retirée le temps d'une capture.
pub(super) struct Table {
    current: ShortcutMap,
    is_suspended: bool,
    /// Le minuteur de reprise d'office (0 : aucun).
    pub(super) timer: usize,
    /// Les actions posées dans Windows, telles que le fil les connaît (au lancement, celles que `run` a posées).
    posed: Vec<ShortcutAction>,
}

impl Table {
    pub(super) fn new(current: ShortcutMap, posed: Vec<ShortcutAction>) -> Self {
        publish_in_force(&current);
        Self {
            current,
            is_suspended: false,
            timer: 0,
            posed,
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

    /// Pose la nouvelle table. Si Windows refuse une action qui change (ou qui était posée), repose l'ancienne
    /// et nomme l'action. Un raccourci déjà bloqué par une autre application, inchangé, est seulement
    /// journalisé. Dans les deux cas la capture, s'il y en avait une, est finie. Rend les actions posées.
    fn apply(&mut self, next: ShortcutMap) -> Result<Vec<ShortcutAction>, ShortcutAction> {
        let was_posed = self.posed.clone();
        unregister_all();
        let outcome = register_all(&next);
        self.end_capture();
        for (_, result) in &outcome {
            if let Err(why) = result {
                eprintln!("raccourci refusé par Windows : {why}");
            }
        }
        self.posed = posed_of(&outcome);
        let Some(action) = refused_by(&self.current, &next, &was_posed, &failed_of(&outcome))
        else {
            publish_in_force(&next);
            self.current = next;
            return Ok(self.posed.clone());
        };
        unregister_all();
        self.posed = posed_of(&register_all(&self.current));
        Err(action)
    }

    fn suspend(&mut self) {
        if self.is_suspended {
            return;
        }
        self.posed = unregister_all();
        self.is_suspended = true;
        // SAFETY : minuteur du fil, sans fenêtre ; son numéro est rendu par Windows.
        self.timer = unsafe { SetTimer(None, 0, CAPTURE_LIMIT_MS, None) };
    }

    pub(super) fn resume(&mut self) {
        if !self.is_suspended {
            return;
        }
        self.end_capture();
        let outcome = register_all(&self.current);
        for (_, result) in &outcome {
            if let Err(why) = result {
                eprintln!("raccourci non reposé : {why}");
            }
        }
        self.posed = posed_of(&outcome);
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

/// Raccourcis en vigueur (posés par le fil des raccourcis), lus sans verrou par le crochet clavier.
pub(super) static IN_FORCE: LazyLock<Vec<HeldShortcut>> = LazyLock::new(|| {
    ShortcutAction::ALL
        .map(|action| HeldShortcut::new(action.origin()))
        .to_vec()
});

fn publish_in_force(table: &ShortcutMap) {
    IN_FORCE
        .iter()
        .zip(ShortcutAction::ALL)
        .for_each(|(slot, action)| slot.set(table.get(action)));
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

/// Retire les raccourcis posés par ce fil ; rend les actions qui l'étaient.
pub(super) fn unregister_all() -> Vec<ShortcutAction> {
    ShortcutAction::ALL
        .into_iter()
        .filter(|action| {
            // SAFETY : raccourci posé par ce fil ; un raccourci absent donne une erreur, sans objet ici.
            unsafe { UnregisterHotKey(None, id_of(*action)) }.is_ok()
        })
        .collect()
}

/// Les actions que Windows a acceptées dans cette pose.
pub(super) fn posed_of(outcome: &[(ShortcutAction, Result<(), String>)]) -> Vec<ShortcutAction> {
    outcome
        .iter()
        .filter(|(_, result)| result.is_ok())
        .map(|(action, _)| *action)
        .collect()
}

fn failed_of(outcome: &[(ShortcutAction, Result<(), String>)]) -> Vec<ShortcutAction> {
    outcome
        .iter()
        .filter(|(_, result)| result.is_err())
        .map(|(action, _)| *action)
        .collect()
}

/// La décision après une pose, sans Windows : l'action qui fait refuser la nouvelle table, ou `None` si elle
/// est acceptée. Refus si Windows refuse une action dont le raccourci change, ou une action qui était posée ;
/// un raccourci bloqué par une autre application, inchangé et jamais posé, ne bloque pas les autres changements.
fn refused_by(
    current: &ShortcutMap,
    next: &ShortcutMap,
    was_posed: &[ShortcutAction],
    failed: &[ShortcutAction],
) -> Option<ShortcutAction> {
    failed
        .iter()
        .copied()
        .find(|action| current.get(*action) != next.get(*action) || was_posed.contains(action))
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
    use crate::features::input::domain::shortcut::Shortcut;

    #[test]
    fn every_action_has_its_own_id_and_is_found_again() {
        for action in ShortcutAction::ALL {
            assert_eq!(action_of(id_of(action)), Some(action));
        }
        assert_eq!(action_of(0), None);
        assert_eq!(action_of(99), None);
    }

    /// Le zoom passe de Ctrl + Maj + G à Ctrl + Alt + Z.
    fn zoom_moved() -> ShortcutMap {
        let ctrl_alt_z = Shortcut {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: 0x5A,
        };
        ShortcutMap::default()
            .with(ShortcutAction::Zoom, ctrl_alt_z)
            .unwrap()
    }

    #[test]
    fn an_unchanged_action_blocked_at_launch_does_not_block_another_change() {
        let posed = [
            ShortcutAction::Record,
            ShortcutAction::Zoom,
            ShortcutAction::Annotate,
        ];
        let refused = refused_by(
            &ShortcutMap::default(),
            &zoom_moved(),
            &posed,
            &[ShortcutAction::Spotlight],
        );
        assert_eq!(refused, None);
    }

    #[test]
    fn a_changed_action_refused_by_windows_refuses_the_table_and_is_named() {
        let refused = refused_by(
            &ShortcutMap::default(),
            &zoom_moved(),
            &[],
            &[ShortcutAction::Zoom],
        );
        assert_eq!(refused, Some(ShortcutAction::Zoom));
    }

    #[test]
    fn an_unchanged_action_that_was_posed_and_is_now_refused_refuses_the_table() {
        let refused = refused_by(
            &ShortcutMap::default(),
            &zoom_moved(),
            &[ShortcutAction::Spotlight],
            &[ShortcutAction::Spotlight],
        );
        assert_eq!(refused, Some(ShortcutAction::Spotlight));
    }

    #[test]
    fn without_any_refusal_the_table_is_accepted() {
        let refused = refused_by(
            &ShortcutMap::default(),
            &zoom_moved(),
            &[ShortcutAction::Zoom],
            &[],
        );
        assert_eq!(refused, None);
    }

    #[test]
    fn posed_of_keeps_only_the_actions_windows_accepted() {
        let outcome = [
            (ShortcutAction::Record, Err("déjà pris".to_string())),
            (ShortcutAction::Zoom, Ok(())),
        ];
        assert_eq!(posed_of(&outcome), vec![ShortcutAction::Zoom]);
    }
}
