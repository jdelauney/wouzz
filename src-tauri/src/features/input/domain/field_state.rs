// État du champ de saisie actif : « mot de passe », « pas un mot de passe » ou « inconnu ».
// Les règles de l'affichage des touches n'affichent rien tant que le champ n'est pas confirmé
// comme ordinaire : un type qu'on ne sait pas lire se traite comme un mot de passe.
//
// Pur et sans Windows : le suivi du focus (UI Automation) écrit l'état, le hook clavier le lit.
// Seule la propriété « mot de passe » du champ circule ici, jamais sa valeur ni son nom.
//
// Pour le texte tapé (option « Afficher aussi la frappe »), l'état ne suffit pas : entre le vrai
// changement de focus et son traitement par le suivi, une touche peut être jugée avec l'ancien
// état. L'état porte donc aussi un numéro de génération (changé à chaque événement de focus et à
// chaque changement d'état) et un compteur de relectures du champ : un caractère n'est montré que
// si, après son appui, le champ a été relu et confirmé ordinaire, sans changement entre-temps.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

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

/// Cliché pris à l'appui d'une touche : la génération du focus et le nombre de relectures déjà
/// commencées. Pas de `Debug` : il accompagne une touche.
#[derive(Clone, Copy)]
pub struct FocusStamp {
    generation: u64,
    reads_started: u64,
}

/// Verdict sur un caractère tapé, une fois son cliché comparé à l'état courant.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    /// Le champ a été relu après l'appui, sans changement : le caractère peut s'afficher.
    Confirmed,
    /// Pas encore de relecture postérieure à l'appui : on attend.
    Waiting,
    /// Le focus a bougé, ou le champ n'est plus confirmé ordinaire : le caractère est jeté.
    Rejected,
}

/// « Ce caractère tapé tout à l'heure peut-il s'afficher ? » : la question que pose le texte tapé.
pub trait FocusConfirmation {
    fn confirm(&self, stamp: &FocusStamp) -> Confirmation;
}

/// Ce que partagent le fil de suivi (seul écrivain) et ses lecteurs, en variables atomiques :
/// le hook clavier ne prend aucun verrou et n'attend personne.
struct Shared {
    code: AtomicU8,
    generation: AtomicU64,
    reads_started: AtomicU64,
    reads_done: AtomicU64,
}

/// État du champ partagé entre le fil de suivi (qui l'écrit) et le hook clavier (qui le lit).
#[derive(Clone)]
pub struct SharedFieldState {
    shared: Arc<Shared>,
}

impl SharedFieldState {
    /// Au départ l'état est « inconnu » : rien ne s'affiche tant que le suivi n'a rien confirmé.
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Shared {
                code: AtomicU8::new(CODE_UNKNOWN),
                generation: AtomicU64::new(0),
                reads_started: AtomicU64::new(0),
                reads_done: AtomicU64::new(0),
            }),
        }
    }

    /// Publie l'état du champ ; la génération change seulement si l'état change (une relève qui
    /// confirme le même état ne doit pas jeter les caractères en attente). Un seul fil écrit.
    pub fn set(&self, state: FieldState) {
        if self.field_state() != state {
            self.shared.generation.fetch_add(1, Ordering::SeqCst);
        }
        self.shared.code.store(state.to_code(), Ordering::SeqCst);
    }

    /// Le focus vient de bouger : nouvelle génération, et « inconnu » tout de suite, avant la
    /// relecture du champ.
    pub fn focus_changed(&self) {
        self.shared.generation.fetch_add(1, Ordering::SeqCst);
        self.shared.code.store(CODE_UNKNOWN, Ordering::SeqCst);
    }

    /// Le suivi commence à relire le champ au focus.
    pub fn begin_read(&self) {
        self.shared.reads_started.fetch_add(1, Ordering::SeqCst);
    }

    /// Le suivi a fini de relire le champ : il publie l'état lu, puis compte la relecture.
    pub fn finish_read(&self, state: FieldState) {
        self.set(state);
        self.shared.reads_done.fetch_add(1, Ordering::SeqCst);
    }

    /// Cliché à prendre à l'appui d'une touche ; `None` si le champ n'est pas confirmé ordinaire
    /// (le caractère n'a alors aucune chance de s'afficher). Génération lue AVANT l'état : un
    /// changement entre les deux lectures donne un cliché périmé, donc un caractère jeté.
    pub fn stamp(&self) -> Option<FocusStamp> {
        let generation = self.shared.generation.load(Ordering::SeqCst);
        let reads_started = self.shared.reads_started.load(Ordering::SeqCst);
        self.field_state().allows_display().then_some(FocusStamp {
            generation,
            reads_started,
        })
    }
}

impl Default for SharedFieldState {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusProbe for SharedFieldState {
    fn field_state(&self) -> FieldState {
        FieldState::from_code(self.shared.code.load(Ordering::SeqCst))
    }
}

impl FocusConfirmation for SharedFieldState {
    /// Confirmé seulement si une relecture commencée APRÈS l'appui est terminée, que le champ y a
    /// été lu ordinaire, et que le focus n'a pas bougé depuis l'appui. Une relecture déjà en cours
    /// à l'appui ne compte pas : elle a pu lire l'ancien champ.
    fn confirm(&self, stamp: &FocusStamp) -> Confirmation {
        let reads_done = self.shared.reads_done.load(Ordering::SeqCst);
        let is_ordinary = self.field_state().allows_display();
        let generation = self.shared.generation.load(Ordering::SeqCst);
        if generation != stamp.generation || !is_ordinary {
            Confirmation::Rejected
        } else if reads_done > stamp.reads_started {
            Confirmation::Confirmed
        } else {
            Confirmation::Waiting
        }
    }
}
