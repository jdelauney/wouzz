// État du champ de saisie actif : « mot de passe », « pas un mot de passe » ou « inconnu ».
// Les règles de l'affichage des touches n'affichent rien tant que le champ n'est pas confirmé
// comme ordinaire : un type qu'on ne sait pas lire se traite comme un mot de passe.
//
// Pur et sans Windows : le suivi du focus (UI Automation) écrit l'état, le hook clavier le lit.
// Seule la propriété « mot de passe » du champ circule ici, jamais sa valeur ni son nom.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

/// Ce qu'on sait du champ qui a le focus. Pas de `Debug`, comme les touches : rien à journaliser.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldState {
    /// Champ confirmé comme n'étant pas un mot de passe : seul état où une touche peut s'afficher.
    NotPassword,
    Password,
    /// Type illisible, erreur, suivi pas encore démarré : traité comme un mot de passe.
    Unknown,
}

impl FieldState {
    /// Seul `NotPassword` laisse passer une touche : les deux autres états la retiennent.
    pub fn allows_display(self) -> bool {
        self == Self::NotPassword
    }

    fn to_code(self) -> u8 {
        match self {
            Self::NotPassword => CODE_NOT_PASSWORD,
            Self::Password => CODE_PASSWORD,
            Self::Unknown => CODE_UNKNOWN,
        }
    }

    /// Tout code inattendu se lit « inconnu » : le doute ne laisse jamais rien passer.
    fn from_code(code: u8) -> Self {
        match code {
            CODE_NOT_PASSWORD => Self::NotPassword,
            CODE_PASSWORD => Self::Password,
            _ => Self::Unknown,
        }
    }
}

const CODE_NOT_PASSWORD: u8 = 0;
const CODE_PASSWORD: u8 = 1;
const CODE_UNKNOWN: u8 = 2;

/// « Le champ actif est-il un mot de passe ? » : la question que posent les règles, quel que soit
/// celui qui y répond (suivi UI Automation en production, doublure dans les tests).
pub trait FocusProbe {
    fn field_state(&self) -> FieldState;
}

/// État du champ partagé entre le fil de suivi (qui l'écrit) et le hook clavier (qui le lit),
/// dans une variable atomique : le hook ne prend aucun verrou et n'attend personne.
#[derive(Clone)]
pub struct SharedFieldState {
    code: Arc<AtomicU8>,
}

impl SharedFieldState {
    /// Au départ l'état est « inconnu » : rien ne s'affiche tant que le suivi n'a rien confirmé.
    pub fn new() -> Self {
        Self {
            code: Arc::new(AtomicU8::new(CODE_UNKNOWN)),
        }
    }

    pub fn set(&self, state: FieldState) {
        self.code.store(state.to_code(), Ordering::Relaxed);
    }
}

impl Default for SharedFieldState {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusProbe for SharedFieldState {
    fn field_state(&self) -> FieldState {
        FieldState::from_code(self.code.load(Ordering::Relaxed))
    }
}
