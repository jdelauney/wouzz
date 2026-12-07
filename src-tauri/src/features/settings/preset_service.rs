// Les préréglages du créateur en cours de Wouzz, lus une fois au lancement. Géré par Tauri : les Réglages
// y enregistrent un préréglage, le panneau en lit les noms.
// Même règle que `SettingsService` : écrire d'abord, retenir ensuite (si le fichier ne peut pas être
// écrit, la liste en mémoire reste telle quelle), une écriture à la fois, et la liste n'est jamais tenue
// pendant l'écriture disque (le panneau la lit sur le fil principal).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::SettingsService;
use super::domain::appearance::Appearance;
use super::domain::preset_book::{PresetBook, PresetContent, PresetSaveError, PresetsStore};
use super::domain::presets::{Preset, TUTORIAL_PRESET_NAME};
use super::infrastructure::presets_store::FilePresetsStore;
use super::preset_live::{LaunchSwitches, LiveSettings};

pub use super::preset_action::{PresetAction, PresetActionError};

// Le suivi du « (modifié) » et des interrupteurs du lancement : `preset_service/modified.rs`.
mod modified;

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
    /// La bulle caméra et le son du PC au lancement, tant que le créateur ne les a pas changés.
    launch: Mutex<LaunchSwitches>,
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
            launch: Mutex::new(LaunchSwitches::default()),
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
    pub fn create(&self, raw_name: &str, content: PresetContent) -> Result<(), PresetActionError> {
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
    ) -> Result<(), PresetActionError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let content = live.read();
        let name = self.add(raw_name, content)?;
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(content);
        self.keep_in_settings(settings, &name, live);
        Ok(())
    }

    /// Ajoute et écrit, sous le verrou de l'appelant ; rend le nom retenu (espaces du début et de la fin retirés).
    fn add(&self, raw_name: &str, content: PresetContent) -> Result<String, PresetActionError> {
        let mut updated = self.snapshot();
        updated
            .create(raw_name, content)
            .map_err(PresetActionError::Refused)?;
        self.write(&updated, PresetAction::Create)?;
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
        // Le choix pose aussi la bulle caméra et le son du PC : ils comptent désormais.
        *self.launch.lock().unwrap_or_else(PoisonError::into_inner) = LaunchSwitches::default();
        self.keep_in_settings(settings, name, live);
        Some(content)
    }

    /// « Mettre à jour » : les réglages en vie remplacent ceux du préréglage actif. « Tutoriel » est refusé.
    /// La bulle caméra et le son du PC non touchés depuis le lancement gardent leur valeur enregistrée.
    pub fn update_active(
        &self,
        settings: &SettingsService,
        live: &LiveSettings,
    ) -> Result<(), PresetActionError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let name = settings.active_preset_name();
        let observed = self.observe_launch(live);
        let saved = self.snapshot().content_of(&name).unwrap_or(observed);
        let content = self.keep_untouched(observed, &saved);
        let mut updated = self.snapshot();
        updated
            .update(&name, content)
            .map_err(PresetActionError::Refused)?;
        self.write(&updated, PresetAction::Update)?;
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
    ) -> Result<(), PresetActionError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        let new_name = updated
            .rename(name, raw_new_name)
            .map_err(PresetActionError::Refused)?;
        let is_active = settings.active_preset_name() == name;
        // Le nom actif d'abord : s'il ne s'écrit pas, rien n'a changé ; si la liste ne s'écrit pas
        // ensuite, le nom actif revient à l'ancien.
        if is_active {
            Self::keep_active_name(settings, &new_name)
                .map_err(|_| PresetActionError::NotSaved(PresetAction::Rename))?;
        }
        if let Err(error) = self.write(&updated, PresetAction::Rename) {
            if is_active && let Err(reverted) = Self::keep_active_name(settings, name) {
                eprintln!("préréglages : retour du nom actif non gardé : {reverted}");
            }
            return Err(error);
        }
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(())
    }

    /// Supprime un préréglage du créateur. Rend `true` si c'était le préréglage actif : l'appelant choisit
    /// alors « Tutoriel » (`choose`, qui suit aussi la bulle caméra). « Tutoriel » est refusé.
    pub fn delete(
        &self,
        name: &str,
        settings: &SettingsService,
    ) -> Result<bool, PresetActionError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        updated.delete(name).map_err(PresetActionError::Refused)?;
        self.write(&updated, PresetAction::Delete)?;
        *self.book.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(settings.active_preset_name() == name)
    }

    /// Écrit la liste ; une écriture refusée devient le message de l'action, ou celui d'un fichier non lu
    /// au lancement. Sous le verrou de l'appelant.
    fn write(&self, book: &PresetBook, action: PresetAction) -> Result<(), PresetActionError> {
        self.store.save_checked(book).map_err(|error| match error {
            PresetSaveError::NotRead => PresetActionError::NotRead,
            PresetSaveError::Disk(error) => {
                eprintln!("préréglages : écriture impossible : {error}");
                PresetActionError::NotSaved(action)
            }
        })
    }

    /// La bulle caméra a fini de suivre le préréglage choisi : sa position réelle devient la référence du
    /// « (modifié) ». Une bulle occupée ou une webcam absente ne fait ainsi pas apparaître « (modifié) ».
    pub fn settle_camera_switch(&self, is_on: bool) {
        if let Some(reference) = self
            .baseline
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            reference.effects.camera = is_on;
        }
    }

    fn keep_active_name(settings: &SettingsService, name: &str) -> std::io::Result<()> {
        settings.update(|current| current.active_preset = name.to_string())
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
