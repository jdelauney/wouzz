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
// chaque changement d'état) et l'instant de début de la dernière relecture terminée : un caractère
// n'est montré que si une relecture, commencée assez tard après son appui, a confirmé le champ
// ordinaire, sans changement entre-temps. Une relecture commencée avant ce délai peut encore lire
// l'ancien champ.

use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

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

/// Valeur de « aucune relecture terminée » : plus grande que tout instant borné par `nanos_since_base`.
const NO_READ: u64 = u64::MAX;

/// Repère commun des instants stockés dans les variables atomiques. Initialisé par
/// `SharedFieldState::new`, avant toute touche : un instant pris ensuite ne lui est jamais antérieur.
fn clock_base() -> Instant {
    static BASE: OnceLock<Instant> = OnceLock::new();
    *BASE.get_or_init(Instant::now)
}

/// Nanosecondes depuis `clock_base`, bornées pour que `NO_READ` reste distinct.
fn nanos_since_base(instant: Instant) -> u64 {
    let nanos = instant.saturating_duration_since(clock_base()).as_nanos();
    u64::try_from(nanos).map_or(NO_READ - 1, |value| value.min(NO_READ - 1))
}

/// « Le champ actif est-il un mot de passe ? » : la question que posent les règles, quel que soit
/// celui qui y répond (suivi UI Automation en production, doublure dans les tests).
pub trait FocusProbe {
    fn field_state(&self) -> FieldState;
}

/// Cliché pris à l'appui d'une touche : la génération du focus. Pas de `Debug` : il accompagne une touche.
#[derive(Clone, Copy)]
pub struct FocusStamp {
    generation: u64,
}

/// Verdict sur un caractère tapé, une fois son cliché comparé à l'état courant.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    /// Une relecture commencée assez tard après l'appui a confirmé le champ : le caractère peut s'afficher.
    Confirmed,
    /// Pas encore de relecture commencée assez tard : on attend.
    Waiting,
    /// Le focus a bougé, ou le champ n'est plus confirmé ordinaire : le caractère est jeté.
    Rejected,
}

/// « Ce caractère tapé tout à l'heure peut-il s'afficher ? » : la question que pose le texte tapé.
pub trait FocusConfirmation {
    /// `read_after` : instant à partir duquel une relecture doit avoir commencé (appui + délai).
    fn confirm(&self, stamp: &FocusStamp, read_after: Instant) -> Confirmation;
}

/// Ce que partagent le fil de suivi (seul écrivain) et ses lecteurs, en variables atomiques :
/// le hook clavier ne prend aucun verrou et n'attend personne.
struct Shared {
    code: AtomicU8,
    generation: AtomicU64,
    /// Début de la relecture en cours (nanosecondes depuis `clock_base`).
    current_read_start_ns: AtomicU64,
    /// Début de la dernière relecture terminée, `NO_READ` tant qu'il n'y en a pas.
    last_read_start_ns: AtomicU64,
}

/// État du champ partagé entre le fil de suivi (qui l'écrit) et le hook clavier (qui le lit).
#[derive(Clone)]
pub struct SharedFieldState {
    shared: Arc<Shared>,
}

impl SharedFieldState {
    /// Au départ l'état est « inconnu » : rien ne s'affiche tant que le suivi n'a rien confirmé.
    pub fn new() -> Self {
        clock_base();
        Self {
            shared: Arc::new(Shared {
                code: AtomicU8::new(CODE_UNKNOWN),
                generation: AtomicU64::new(0),
                current_read_start_ns: AtomicU64::new(0),
                last_read_start_ns: AtomicU64::new(NO_READ),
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

    /// Le suivi commence à relire le champ au focus : l'instant de début est noté.
    pub fn begin_read(&self) {
        let started = nanos_since_base(Instant::now());
        self.shared
            .current_read_start_ns
            .store(started, Ordering::SeqCst);
    }

    /// Le suivi a fini de relire le champ : il publie l'état lu, puis note le début de cette relecture.
    pub fn finish_read(&self, state: FieldState) {
        self.set(state);
        let started = self.shared.current_read_start_ns.load(Ordering::SeqCst);
        self.shared
            .last_read_start_ns
            .store(started, Ordering::SeqCst);
    }

    /// Cliché à prendre à l'appui d'une touche ; `None` si le champ n'est pas confirmé ordinaire
    /// (le caractère n'a alors aucune chance de s'afficher). Génération lue AVANT l'état : un
    /// changement entre les deux lectures donne un cliché périmé, donc un caractère jeté.
    pub fn stamp(&self) -> Option<FocusStamp> {
        let generation = self.shared.generation.load(Ordering::SeqCst);
        self.field_state()
            .allows_display()
            .then_some(FocusStamp { generation })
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
    /// Confirmé seulement si la dernière relecture terminée a COMMENCÉ à `read_after` ou après (appui
    /// + délai), que le champ y a été lu ordinaire, et que le focus n'a pas bougé depuis l'appui.
    ///
    /// Une relecture commencée plus tôt peut avoir lu l'ancien champ : elle ne compte pas.
    fn confirm(&self, stamp: &FocusStamp, read_after: Instant) -> Confirmation {
        let last_read_start = self.shared.last_read_start_ns.load(Ordering::SeqCst);
        let is_ordinary = self.field_state().allows_display();
        let generation = self.shared.generation.load(Ordering::SeqCst);
        let is_read_after =
            last_read_start != NO_READ && last_read_start >= nanos_since_base(read_after);
        if generation != stamp.generation || !is_ordinary {
            Confirmation::Rejected
        } else if is_read_after {
            Confirmation::Confirmed
        } else {
            Confirmation::Waiting
        }
    }
}
