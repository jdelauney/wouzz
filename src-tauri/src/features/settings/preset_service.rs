// Les préréglages du créateur en cours de Wouzz, lus une fois au lancement. Géré par Tauri : les Réglages
// y enregistrent un préréglage, le panneau en lit les noms.
// Même règle que `SettingsService` : écrire d'abord, retenir ensuite (si le fichier ne peut pas être
// écrit, la liste en mémoire reste telle quelle), une écriture à la fois, et la liste n'est jamais tenue
// pendant l'écriture disque (le panneau la lit sur le fil principal).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::domain::preset_book::{PresetBook, PresetContent, PresetError, PresetsStore};
use super::infrastructure::presets_store::FilePresetsStore;

const NOT_SAVED_MESSAGE: &str = "Wouzz n'a pas pu enregistrer ce préréglage : il n'a pas été créé. Vérifiez la place sur le disque.";

/// Pourquoi un préréglage n'a pas été créé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateError {
    /// Les règles de la liste le refusent (nom vide, pris, trop long, 20 déjà).
    Refused(PresetError),
    /// Le fichier n'a pas pu être écrit : rien n'est créé.
    NotSaved,
}

impl CreateError {
    /// Le message du créateur : jamais de détail technique.
    pub fn message(self) -> &'static str {
        match self {
            Self::Refused(error) => error.message(),
            Self::NotSaved => NOT_SAVED_MESSAGE,
        }
    }
}

pub struct PresetService {
    store: Arc<dyn PresetsStore>,
    book: Mutex<PresetBook>,
    /// Copie, écriture et remplacement se font sous ce verrou : deux créations simultanées ne s'écrasent pas.
    writing: Mutex<()>,
    /// Une entrée du fichier lu au lancement a été écartée et n'a pas encore été signalée.
    discard_to_report: AtomicBool,
}

impl PresetService {
    pub fn load(store: Arc<dyn PresetsStore>) -> Self {
        let loaded = store.load();
        Self {
            store,
            book: Mutex::new(loaded.book),
            writing: Mutex::new(()),
            discard_to_report: AtomicBool::new(loaded.has_discarded),
        }
    }

    /// Les préréglages du fichier `%APPDATA%\Wouzz\presets.json`.
    pub fn load_from_app_data() -> Self {
        Self::load(Arc::new(FilePresetsStore::in_app_data()))
    }

    /// Vrai une seule fois si le fichier lu au lancement avait des entrées écartées : l'appelant envoie
    /// alors la notification, après le démarrage.
    pub fn take_discard_to_report(&self) -> bool {
        self.discard_to_report.swap(false, Ordering::AcqRel)
    }

    /// Les noms à montrer : « Tutoriel » d'abord, puis ceux du créateur.
    pub fn names(&self) -> Vec<String> {
        self.snapshot().names()
    }

    /// Enregistre ces réglages sous un nom. Rien n'est écrasé ni créé si le nom ou la limite le refusent,
    /// ou si le fichier ne peut pas être écrit.
    pub fn create(&self, raw_name: &str, content: PresetContent) -> Result<(), CreateError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        updated
            .create(raw_name, content)
            .map_err(CreateError::Refused)?;
        if let Err(error) = self.store.save(&updated) {
            eprintln!("préréglages : écriture impossible : {error}");
            return Err(CreateError::NotSaved);
        }
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(())
    }

    fn snapshot(&self) -> PresetBook {
        self.book
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
