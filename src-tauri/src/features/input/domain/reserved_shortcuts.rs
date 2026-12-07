// Les combinaisons que Windows garde pour lui : Wouzz les refuse d'office, avant même d'essayer de les poser,
// pour dire « réservé par Windows » plutôt qu'un échec vague. La liste couvre les combinaisons connues ;
// une combinaison que Windows refuse sans être ici échoue à la pose et reçoit le message « autre application ».

use super::shortcut::Shortcut;

const KEY_TAB: u32 = 0x09;
const KEY_ESCAPE: u32 = 0x1B;
const KEY_DELETE: u32 = 0x2E;
const KEY_F4: u32 = 0x73;
const KEY_F12: u32 = 0x7B;
/// Win + une de ces lettres ouvre ou pilote le système (verrouiller, bureau, explorateur, exécuter…).
const WIN_LETTERS: &[u8] = b"ADEILMPRSVX";

/// Les modificateurs qui comptent : Ctrl, Alt, Maj, Win.
fn is_exactly(shortcut: Shortcut, ctrl: bool, alt: bool, shift: bool, win: bool) -> bool {
    (shortcut.ctrl, shortcut.alt, shortcut.shift, shortcut.win) == (ctrl, alt, shift, win)
}

/// Windows garde cette combinaison : verrouillage, changement de fenêtre, fermeture, écran de sécurité,
/// menu Démarrer, gestionnaire des tâches, déboguage (F12 seule), et Win + lettre du système.
pub fn is_reserved(shortcut: Shortcut) -> bool {
    let key = shortcut.key;
    let is_win_letter = shortcut.win
        && !shortcut.ctrl
        && !shortcut.alt
        && u8::try_from(key).is_ok_and(|letter| WIN_LETTERS.contains(&letter));
    is_win_letter
        || (is_exactly(shortcut, false, true, false, false)
            && matches!(key, KEY_TAB | KEY_ESCAPE | KEY_F4))
        || (is_exactly(shortcut, true, true, false, false) && key == KEY_DELETE)
        || (is_exactly(shortcut, true, false, false, false) && key == KEY_ESCAPE)
        || (is_exactly(shortcut, true, false, true, false) && key == KEY_ESCAPE)
        || (is_exactly(shortcut, false, false, false, true) && key == KEY_TAB)
        || (is_exactly(shortcut, false, false, false, false) && key == KEY_F12)
}
