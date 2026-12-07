// Les préréglages du créateur en cours de Wouzz, lus une fois au lancement. Géré par Tauri : les Réglages
// y enregistrent un préréglage, le panneau en lit les noms.
// Même règle que `SettingsService` : écrire d'abord, retenir ensuite (si le fichier ne peut pas être
// écrit, la liste en mémoire reste telle quelle), une écriture à la fois, et la liste n'est jamais tenue
// pendant l'écriture disque (le panneau la lit sur le fil principal).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::SettingsService;
use super::domain::appearance::Appearance;
use super::domain::preset_book::{PresetBook, PresetContent, PresetError, PresetsStore};
use super::domain::presets::{Preset, TUTORIAL_PRESET_NAME};
use super::infrastructure::presets_store::FilePresetsStore;
use super::preset_live::LiveSettings;

const NOT_SAVED_MESSAGE: &str = "Wouzz n'a pas pu enregistrer ce préréglage : il n'a pas été créé. Vérifiez la place sur le disque.";

/// Pourquoi un préréglage n'a pas été créé ou mis à jour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateError {
    /// Les règles de la liste le refusent (nom vide, pris, trop long, 20 déjà).
    Refused(PresetError),
    /// Le fichier n'a pas pu être écrit : rien n'est créé ni changé.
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
    /// Les réglages du préréglage actif tels qu'ils ont été posés (choix, « Mettre à jour », lancement) :
    /// « (modifié) » dès que les réglages en vie en diffèrent. `None` : déjà modifié au lancement (le
    /// drapeau du fichier le disait), jusqu'au prochain choix ou à la prochaine mise à jour.
    baseline: Mutex<Option<PresetContent>>,
}

impl PresetService {
    pub fn load(store: Arc<dyn PresetsStore>) -> Self {
        let loaded = store.load();
        Self {
            store,
            book: Mutex::new(loaded.book),
            writing: Mutex::new(()),
            discard_to_report: AtomicBool::new(loaded.has_discarded),
            baseline: Mutex::new(None),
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
        self.add(raw_name, content).map(|_| ())
    }

    /// « Enregistrer mes réglages » : comme `create` avec les réglages en vie, et le préréglage créé devient
    /// le préréglage actif, sans « (modifié) » (ses réglages sont ceux qui sont en vie).
    pub fn create_and_activate(
        &self,
        raw_name: &str,
        settings: &SettingsService,
        live: &LiveSettings,
    ) -> Result<(), CreateError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let content = live.read();
        let name = self.add(raw_name, content)?;
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(content);
        self.keep_in_settings(settings, &name, live);
        Ok(())
    }

    /// Ajoute et écrit, sous le verrou de l'appelant ; rend le nom retenu (espaces du début et de la fin retirés).
    fn add(&self, raw_name: &str, content: PresetContent) -> Result<String, CreateError> {
        let mut updated = self.snapshot();
        updated
            .create(raw_name, content)
            .map_err(CreateError::Refused)?;
        if let Err(error) = self.store.save(&updated) {
            eprintln!("préréglages : écriture impossible : {error}");
            return Err(CreateError::NotSaved);
        }
        let name = raw_name.trim().to_string();
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(name)
    }

    /// Le contenu du préréglage de ce nom (« Tutoriel » compris).
    pub fn content_of(&self, name: &str) -> Option<PresetContent> {
        self.snapshot().content_of(name)
    }

    /// Les réglages d'apparence auxquels « Rétablir » revient : ceux du préréglage actif.
    pub fn reset_source(&self, settings: &SettingsService) -> Appearance {
        self.content_of(&settings.active_preset_name())
            .map_or_else(Appearance::tutorial, |content| content.appearance)
    }

    /// Au lancement, avant de poser les effets : le préréglage actif doit exister. Un nom qui a disparu de
    /// `presets.json` (fichier modifié, entrée écartée) redonne « Tutoriel » et ses valeurs. Rend le contenu
    /// du préréglage actif.
    pub fn settle_active(&self, settings: &SettingsService) -> PresetContent {
        let name = settings.active_preset_name();
        if let Some(content) = self.content_of(&name) {
            return content;
        }
        let tutorial = Preset::tutorial().content();
        settings.appearance_state().replace(&tutorial.appearance);
        let saved = settings.update(|current| {
            current.active_preset = TUTORIAL_PRESET_NAME.to_string();
            current.preset_modified = false;
            current.appearance = tutorial.appearance;
        });
        if let Err(error) = saved {
            eprintln!("préréglages : retour à « Tutoriel » non gardé : {error}");
        }
        tutorial
    }

    /// Une fois tous les états en place : ce qui est en vie devient la référence du préréglage actif, sauf si
    /// le fichier le disait déjà modifié.
    pub fn begin(&self, settings: &SettingsService, live: &LiveSettings) {
        let reference = (!settings.is_preset_modified()).then(|| live.read());
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = reference;
    }

    /// Le préréglage actif a-t-il des réglages changés depuis qu'il a été posé ? Lecture brève, sans disque.
    pub fn is_modified(&self, live: &LiveSettings) -> bool {
        let reference = *self.baseline.lock().unwrap_or_else(PoisonError::into_inner);
        reference.is_none_or(|reference| reference != live.read())
    }

    /// Choisit un préréglage : ses interrupteurs, son apparence, le son du PC et les sous-titres sont posés
    /// aussitôt, il devient actif et n'est plus « modifié ». Rend son contenu (le panneau y lit la bulle
    /// caméra), ou `None` si le nom n'existe pas. Un fichier de réglages qui ne s'écrit pas n'annule pas le
    /// choix : il vaut jusqu'à la fermeture.
    pub fn choose(
        &self,
        name: &str,
        settings: &SettingsService,
        live: &LiveSettings,
        can_enable_captions: bool,
    ) -> Option<PresetContent> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let content = self.snapshot().content_of(name)?;
        live.apply(&content, can_enable_captions);
        // La bulle caméra suit le préréglage sur un autre fil : la référence la compte déjà posée.
        let mut reference = live.read();
        reference.effects.camera = content.effects.camera;
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(reference);
        self.keep_in_settings(settings, name, live);
        Some(content)
    }

    /// « Mettre à jour » : les réglages en vie remplacent ceux du préréglage actif. « Tutoriel » est refusé.
    pub fn update_active(
        &self,
        settings: &SettingsService,
        live: &LiveSettings,
    ) -> Result<(), CreateError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let name = settings.active_preset_name();
        let content = live.read();
        let mut updated = self.snapshot();
        updated
            .update(&name, content)
            .map_err(CreateError::Refused)?;
        if let Err(error) = self.store.save(&updated) {
            eprintln!("préréglages : écriture impossible : {error}");
            return Err(CreateError::NotSaved);
        }
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(content);
        self.keep_in_settings(settings, &name, live);
        Ok(())
    }

    /// Renomme un préréglage du créateur. Renommer le préréglage actif le garde actif sous son nouveau
    /// nom, dans `settings.json` aussi. Rien ne change si la règle ou le fichier refuse : l'ancien nom reste.
    pub fn rename(
        &self,
        name: &str,
        raw_new_name: &str,
        settings: &SettingsService,
    ) -> Result<(), CreateError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        let new_name = updated
            .rename(name, raw_new_name)
            .map_err(CreateError::Refused)?;
        let is_active = settings.active_preset_name() == name;
        // Le nom actif d'abord : s'il ne s'écrit pas, rien n'a changé ; si la liste ne s'écrit pas
        // ensuite, le nom actif revient à l'ancien.
        if is_active {
            Self::keep_active_name(settings, &new_name).map_err(|_| CreateError::NotSaved)?;
        }
        if let Err(error) = self.store.save(&updated) {
            eprintln!("préréglages : écriture impossible : {error}");
            if is_active {
                let _ = Self::keep_active_name(settings, name);
            }
            return Err(CreateError::NotSaved);
        }
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(())
    }

    /// Supprime un préréglage du créateur. Rend `true` si c'était le préréglage actif : l'appelant choisit
    /// alors « Tutoriel » (`choose`, qui suit aussi la bulle caméra). « Tutoriel » est refusé.
    pub fn delete(&self, name: &str, settings: &SettingsService) -> Result<bool, CreateError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        updated.delete(name).map_err(CreateError::Refused)?;
        if let Err(error) = self.store.save(&updated) {
            eprintln!("préréglages : écriture impossible : {error}");
            return Err(CreateError::NotSaved);
        }
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(settings.active_preset_name() == name)
    }

    fn keep_active_name(settings: &SettingsService, name: &str) -> std::io::Result<()> {
        settings.update(|current| current.active_preset = name.to_string())
    }

    /// Garde dans `settings.json` le drapeau « modifié » tel qu'il est en vie : appelé à la fin d'un geste
    /// de réglage (curseur relâché, « Rétablir », fermeture des Réglages). N'écrit que si le drapeau change.
    pub fn keep_modified_flag(&self, settings: &SettingsService, live: &LiveSettings) {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let is_modified = self.is_modified(live);
        if settings.is_preset_modified() == is_modified {
            return;
        }
        if let Err(error) = settings.update(|current| current.preset_modified = is_modified) {
            eprintln!("préréglages : drapeau « modifié » non gardé : {error}");
        }
    }

    /// Le préréglage actif, son état « non modifié », l'apparence et les sous-titres en vie : une seule écriture.
    fn keep_in_settings(&self, settings: &SettingsService, name: &str, live: &LiveSettings) {
        let appearance = live.appearance.current();
        let captions = live.captions.is_enabled();
        let saved = settings.update(|current| {
            current.active_preset = name.to_string();
            current.preset_modified = false;
            current.appearance = appearance;
            current.captions_enabled = captions;
        });
        if let Err(error) = saved {
            eprintln!("préréglages : choix non gardé pour le prochain lancement : {error}");
        }
    }

    fn snapshot(&self) -> PresetBook {
        self.book
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
