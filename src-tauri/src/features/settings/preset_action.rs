// Ce qu'une action sur un préréglage du créateur a échoué à faire, et le message qui le dit à la personne.
// Le service (`preset_service`) le rend ; le panneau et les Réglages le montrent sans détail technique.

use super::domain::preset_book::PresetError;

/// Ce que le créateur voulait faire avec un préréglage : le message d'une écriture impossible le dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetAction {
    Create,
    Update,
    Rename,
    Delete,
}

impl PresetAction {
    /// Le message du créateur quand le fichier ne peut pas être écrit. Il ne parle pas de place sur le
    /// disque : la cause peut aussi être un fichier qui n'a pas pu être lu au lancement.
    fn not_saved_message(self) -> &'static str {
        match self {
            Self::Create => {
                "Ce préréglage n'a pas été créé : le fichier des préréglages ne peut pas être écrit. Réessayez, et redémarrez Wouzz si le problème revient."
            }
            Self::Update => {
                "Ce préréglage n'a pas été mis à jour : le fichier des préréglages ne peut pas être écrit. Réessayez, et redémarrez Wouzz si le problème revient."
            }
            Self::Rename => {
                "Ce préréglage n'a pas été renommé : le fichier des préréglages ne peut pas être écrit. Réessayez, et redémarrez Wouzz si le problème revient."
            }
            Self::Delete => {
                "Ce préréglage n'a pas été supprimé : le fichier des préréglages ne peut pas être écrit. Réessayez, et redémarrez Wouzz si le problème revient."
            }
        }
    }
}

/// Pourquoi une action sur un préréglage n'a pas abouti. Le message est celui du créateur, sans détail technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetActionError {
    /// Les règles de la liste le refusent (nom vide, pris, trop long, 20 déjà).
    Refused(PresetError),
    /// Le fichier n'a pas pu être écrit : rien n'est créé ni changé.
    NotSaved(PresetAction),
    /// Le fichier n'a pas pu être lu au lancement : il n'est pas réécrit, pour ne rien écraser.
    NotRead,
}

impl PresetActionError {
    /// Le message du créateur : jamais de détail technique, et jamais de mention du disque pour un fichier non lu.
    pub fn message(self) -> &'static str {
        match self {
            Self::Refused(error) => error.message(),
            Self::NotSaved(action) => action.not_saved_message(),
            Self::NotRead => {
                "Wouzz n'a pas pu lire vos préréglages au lancement : relancez Wouzz pour les modifier."
            }
        }
    }
}
