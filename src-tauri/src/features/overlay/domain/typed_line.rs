// Texte tapé du bandeau (option « Afficher aussi la frappe ») : la ligne en cours de frappe, avec
// ses caractères EN ATTENTE de confirmation. Chaque modification arrive avec le cliché du focus
// pris à l'appui ; elle ne passe à l'écran qu'une fois le champ relu et confirmé ordinaire après
// l'appui, sans changement de focus entre-temps. Au moindre doute (focus changé, champ qui n'est
// plus ordinaire, relecture qui ne vient pas), TOUTE l'attente et la ligne affichée sont jetées.
// Pur calcul, sans Windows, horloge et confirmation passées en paramètre.
//
// Pas de `Debug` : la ligne garde du texte tapé, qui ne doit jamais finir dans un journal.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::features::input::domain::field_state::{Confirmation, FocusConfirmation, FocusStamp};
use crate::features::input::domain::key_display_rules::TypingEdit;

/// Le texte s'efface environ deux secondes après la dernière touche.
const DISPLAY_DURATION: Duration = Duration::from_secs(2);

/// Attente minimale avant d'afficher un caractère : laisse à Windows le temps de livrer
/// l'événement de focus d'un changement qui précède la touche (quelques ms en pratique, jusqu'à
/// quelques dizaines sous charge). Elle double la relecture du champ, qui reste exigée.
const CONFIRMATION_DELAY: Duration = Duration::from_millis(150);

/// Sans relecture du champ dans ce délai (suivi bloqué, application qui ne répond pas), la
/// modification est jetée : l'absence de confirmation vaut refus.
const CONFIRMATION_TIMEOUT: Duration = Duration::from_secs(1);

/// Caractères gardés sur la pilule : la fin du texte, comme dans un champ qui défile.
const MAX_CHARS: usize = 40;

/// Une modification reçue du hook, pas encore confirmée.
#[derive(Clone, Copy)]
struct PendingEdit {
    edit: TypingEdit,
    stamp: FocusStamp,
    at: Instant,
}

#[derive(Default)]
pub struct TypedLine {
    text: String,
    /// Entrée, Échap, Tab ou déplacement : le prochain caractère commence une nouvelle ligne.
    is_ended: bool,
    /// Instant où le texte s'efface : deux secondes après la dernière touche confirmée.
    until: Option<Instant>,
    pending: VecDeque<PendingEdit>,
}

impl TypedLine {
    /// Met la modification en attente : rien ne s'affiche avant `confirm_pending`.
    pub fn push(&mut self, edit: TypingEdit, stamp: FocusStamp, at: Instant) {
        self.pending.push_back(PendingEdit { edit, stamp, at });
    }

    /// Applique, dans l'ordre, les modifications dont le champ est confirmé. Un refus jette toute
    /// l'attente ET la ligne affichée (le focus a bougé : ce texte n'est plus celui du champ).
    pub fn confirm_pending(&mut self, now: Instant, focus: &impl FocusConfirmation) {
        while let Some(&pending) = self.pending.front() {
            let age = now.saturating_duration_since(pending.at);
            match focus.confirm(&pending.stamp) {
                Confirmation::Rejected => return self.clear(),
                Confirmation::Waiting if age >= CONFIRMATION_TIMEOUT => return self.clear(),
                Confirmation::Waiting => return,
                Confirmation::Confirmed if age < CONFIRMATION_DELAY => return,
                Confirmation::Confirmed => {}
            }
            self.pending.pop_front();
            self.apply(pending.edit, pending.at);
        }
    }

    /// Texte à montrer à l'instant `now`, `None` quand il est vide ou temps de s'effacer.
    pub fn text_at(&self, now: Instant) -> Option<String> {
        let is_visible = self.until.is_some_and(|until| now < until);
        (is_visible && !self.text.is_empty()).then(|| self.text.clone())
    }

    /// Oublie la ligne et l'attente (effets coupés, focus changé).
    pub fn clear(&mut self) {
        self.text.clear();
        self.pending.clear();
        self.is_ended = false;
        self.until = None;
    }

    fn apply(&mut self, edit: TypingEdit, at: Instant) {
        match edit {
            TypingEdit::Char(character) => {
                if self.is_ended {
                    self.text.clear();
                    self.is_ended = false;
                }
                self.text.push(character);
                self.keep_last_chars();
                self.until = Some(at + DISPLAY_DURATION);
            }
            TypingEdit::Backspace if !self.is_ended => {
                self.text.pop();
                self.until = Some(at + DISPLAY_DURATION);
            }
            TypingEdit::Backspace => {}
            TypingEdit::EndLine => self.is_ended = true,
        }
    }

    fn keep_last_chars(&mut self) {
        let excess = self.text.chars().count().saturating_sub(MAX_CHARS);
        if excess > 0 {
            self.text = self.text.chars().skip(excess).collect();
        }
    }
}
