// Réglages de Wouzz : gardés dans `%APPDATA%\Wouzz\settings.json`, ils disent si l'accueil est
// terminé et quel préréglage est actif. Ils ne contiennent rien de la personne.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::features::camera::domain::bubble_placement::BubblePlace;
use crate::features::input::domain::shortcut::ShortcutMap;
use crate::features::recording::MicrophoneEntry;
use domain::appearance::Section;
pub use domain::appearance_state::AppearanceState;
use domain::caption_style::CaptionStyle;
use domain::preset_book::PresetContent;
pub use domain::presets::Preset;
pub use domain::settings::{SETTINGS_VERSION, Settings};
use infrastructure::settings_store::FileSettingsStore;

pub mod domain {
    pub mod appearance;
    pub mod appearance_state;
    pub mod border_color;
    pub mod camera_appearance;
    pub mod caption_style;
    pub mod effects_appearance;
    pub mod onboarding_session;
    pub mod palette;
    pub mod preset_book;
    pub mod presets;
    pub mod setting;
    pub mod settings;
    pub mod tools_appearance;
    pub mod video_folder_choice;
}

pub mod preset_action;
pub mod preset_live;
pub mod preset_service;

pub mod infrastructure {
    pub mod appearance_commands;
    pub mod choice_commands;
    pub mod folder_picker;
    pub mod mic_check;
    pub mod onboarding_window;
    pub mod preset_commands;
    pub mod presets_store;
    pub mod settings_store;
    pub mod settings_window;
    pub mod shape_keeping;
    pub mod shortcut_commands;
}

/// Où les réglages sont gardés (fichier en production, dossier temporaire dans les tests).
pub trait SettingsStore: Send + Sync {
    /// Ne plante jamais : fichier absent, illisible ou abîmé ⇒ réglages par défaut. `was_damaged` dit
    /// qu'un fichier existait mais n'était pas utilisable (un fichier absent, lui, n'est pas un dégât).
    fn load_checked(&self) -> LoadedSettings;

    fn load(&self) -> Settings {
        self.load_checked().settings
    }
    fn save(&self, settings: &Settings) -> io::Result<()>;
}

/// Ce que la lecture du fichier a donné.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedSettings {
    pub settings: Settings,
    pub was_damaged: bool,
}

impl LoadedSettings {
    pub fn intact(settings: Settings) -> Self {
        Self {
            settings,
            was_damaged: false,
        }
    }

    /// Fichier présent mais inutilisable : les réglages du « Tutoriel », et le dégât à signaler.
    pub fn damaged() -> Self {
        Self {
            settings: Settings::default(),
            was_damaged: true,
        }
    }
}

/// Les réglages en cours de Wouzz, lus une fois au lancement. Géré par Tauri : l'accueil
/// demande `is_onboarding_needed` et écrit « Terminer » par `mark_onboarding_done`.
pub struct SettingsService {
    store: Arc<dyn SettingsStore>,
    current: Mutex<Settings>,
    /// Une écriture à la fois : copie, écriture et remplacement se font sous ce verrou, pour que deux
    /// `save_*` simultanés ne s'écrasent pas. `current` n'est jamais tenu pendant l'écriture disque.
    writing: Mutex<()>,
    /// Les réglages d'apparence en cours : le calque les relit, les Réglages les changent. Ils
    /// peuvent être en avance sur `current.appearance` entre deux fins de geste.
    appearance: AppearanceState,
    /// Le fichier lu au lancement était abîmé et n'a pas encore été signalé à la personne.
    damage_to_report: AtomicBool,
}

impl SettingsService {
    pub fn load(store: Arc<dyn SettingsStore>) -> Self {
        let loaded = store.load_checked();
        let appearance = AppearanceState::new(loaded.settings.appearance);
        Self {
            store,
            current: Mutex::new(loaded.settings),
            writing: Mutex::new(()),
            appearance,
            damage_to_report: AtomicBool::new(loaded.was_damaged),
        }
    }

    /// Vrai une seule fois si le fichier lu au lancement était abîmé : l'appelant envoie alors la
    /// notification, après le démarrage. Les valeurs du « Tutoriel » sont déjà en place.
    pub fn take_damage_to_report(&self) -> bool {
        self.damage_to_report.swap(false, Ordering::AcqRel)
    }

    /// Les réglages du fichier `%APPDATA%\Wouzz\settings.json`.
    pub fn load_from_app_data() -> Self {
        Self::load(Arc::new(FileSettingsStore::in_app_data()))
    }

    pub fn is_onboarding_needed(&self) -> bool {
        !self.snapshot().onboarding_done
    }

    /// Le préréglage intégré du nom actif, ou « Tutoriel » si le nom actif n'est pas intégré (préréglage du créateur).
    pub fn builtin_preset(&self) -> Preset {
        self.snapshot().builtin_preset()
    }

    /// Le nom du préréglage actif, « Tutoriel » ou celui d'un préréglage du créateur.
    pub fn active_preset_name(&self) -> String {
        self.snapshot().active_preset
    }

    /// Le drapeau « (modifié) » gardé dans le fichier (relu au lancement).
    pub fn is_preset_modified(&self) -> bool {
        self.snapshot().preset_modified
    }

    /// Effets montrés dès le lancement, sauf pendant l'accueil (« Terminer » les allume).
    pub fn effects_at_launch(&self, active: &PresetContent) -> bool {
        !self.is_onboarding_needed() && active.has_effects()
    }

    /// Mémorise la fin de l'accueil : écrit d'abord, retient ensuite, pour que l'état en mémoire
    /// ne dise pas « terminé » si le fichier n'a pas pu être écrit.
    pub fn mark_onboarding_done(&self) -> io::Result<()> {
        self.update(|settings| settings.onboarding_done = true)
    }

    pub fn camera_bubble(&self) -> Option<BubblePlace> {
        self.snapshot().camera_bubble
    }

    /// Garde la place de la bulle. Appelé une seule fois à la fin d'un déplacement ou d'une série
    /// de crans de molette, jamais à chaque pixel : le disque est lent.
    pub fn save_camera_bubble(&self, place: BubblePlace) -> io::Result<()> {
        self.update(|settings| settings.camera_bubble = Some(place.clamped()))
    }

    pub fn captions_enabled(&self) -> bool {
        self.snapshot().captions_enabled
    }

    /// Garde l'état de la case « Sous-titres » : écrit d'abord, retient ensuite.
    pub fn save_captions_enabled(&self, is_enabled: bool) -> io::Result<()> {
        self.update(|settings| settings.captions_enabled = is_enabled)
    }

    pub fn check_updates_at_startup(&self) -> bool {
        self.snapshot().check_updates_at_startup
    }

    /// Garde le choix « Vérifier les mises à jour au lancement » : écrit d'abord, retient ensuite.
    pub fn save_check_updates_at_startup(&self, is_enabled: bool) -> io::Result<()> {
        self.update(|settings| settings.check_updates_at_startup = is_enabled)
    }

    pub fn microphone(&self) -> Option<MicrophoneEntry> {
        self.snapshot().microphone
    }

    /// Garde le micro choisi (`None` : le micro par défaut de Windows) : écrit d'abord, retient ensuite.
    pub fn save_microphone(&self, microphone: Option<MicrophoneEntry>) -> io::Result<()> {
        self.update(|settings| settings.microphone = microphone)
    }

    /// Les réglages d'apparence en cours, à partager avec le calque.
    pub fn appearance_state(&self) -> AppearanceState {
        self.appearance.clone()
    }

    /// Garde les réglages d'apparence en cours dans le fichier. Appelé à la fin d'un geste (curseur
    /// relâché, pastille cliquée, « Rétablir »), jamais à chaque valeur du curseur : le disque est lent.
    pub fn save_appearance(&self) -> io::Result<()> {
        self.update(|settings| settings.appearance = self.appearance.current())
    }

    /// Comme `save_appearance`, mais n'écrit rien si les valeurs d'apparence sont déjà celles du fichier
    /// (fermeture des Réglages sans geste en cours).
    pub fn save_appearance_if_changed(&self) -> io::Result<()> {
        if self.appearance.current() == self.snapshot().appearance {
            return Ok(());
        }
        self.save_appearance()
    }

    /// « Rétablir » : écrit les valeurs d'apparence en cours et, pour les rubriques dont une partie est
    /// un texte (la caméra, le dossier des vidéos), remet aussi ce texte à son défaut, en une seule écriture.
    pub fn save_reset(&self, section: Section) -> io::Result<()> {
        self.update(|settings| {
            settings.appearance = self.appearance.current();
            match section {
                Section::Camera => settings.camera_device = None,
                Section::Recording => settings.video_folder = None,
                _ => {}
            }
        })
    }

    /// Le nom de la caméra choisie ; `None` : la caméra par défaut de Windows.
    pub fn camera_device(&self) -> Option<String> {
        self.snapshot().camera_device
    }

    /// Garde la caméra choisie (`None` : la caméra par défaut) : écrit d'abord, retient ensuite.
    pub fn save_camera_device(&self, name: Option<String>) -> io::Result<()> {
        self.update(|settings| settings.camera_device = name)
    }

    /// Le dossier des vidéos choisi ; `None` : `Vidéos\Wouzz`.
    pub fn video_folder(&self) -> Option<PathBuf> {
        self.snapshot().video_folder.map(PathBuf::from)
    }

    /// Garde le dossier des vidéos (`None` : `Vidéos\Wouzz`) : écrit d'abord, retient ensuite.
    pub fn save_video_folder(&self, folder: Option<String>) -> io::Result<()> {
        self.update(|settings| settings.video_folder = folder)
    }

    /// Les raccourcis en vigueur (ceux d'origine, sauf ceux que le créateur a changés).
    pub fn shortcuts(&self) -> ShortcutMap {
        self.snapshot().shortcuts
    }

    /// Garde la table des raccourcis : écrit d'abord, retient ensuite.
    pub fn save_shortcuts(&self, shortcuts: ShortcutMap) -> io::Result<()> {
        self.update(|settings| settings.shortcuts = shortcuts)
    }

    /// Le style des sous-titres incrustés (celui d'origine tant que rien n'est choisi).
    pub fn caption_style(&self) -> CaptionStyle {
        self.snapshot().caption_style
    }

    /// Garde le style des sous-titres : écrit d'abord, retient ensuite.
    pub fn save_caption_style(&self, style: CaptionStyle) -> io::Result<()> {
        self.update(|settings| settings.caption_style = style)
    }

    /// L'identifiant du dernier profil d'export utilisé ; `None` avant le premier export.
    pub fn last_export_profile(&self) -> Option<String> {
        self.snapshot().last_export_profile
    }

    /// Garde le dernier profil d'export : écrit d'abord, retient ensuite.
    pub fn save_last_export_profile(&self, profile_id: &str) -> io::Result<()> {
        self.update(|settings| settings.last_export_profile = Some(profile_id.to_string()))
    }

    /// La dernière limite de poids de « Taille maximale », en Mo.
    pub fn last_export_limit(&self) -> Option<u32> {
        self.snapshot().last_export_limit
    }

    pub fn save_last_export_limit(&self, megabytes: u32) -> io::Result<()> {
        self.update(|settings| settings.last_export_limit = Some(megabytes))
    }

    /// Écrit d'abord, retient ensuite : si le fichier ne peut pas être écrit, la mémoire reste telle quelle.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut updated = self.snapshot();
        change(&mut updated);
        self.store.save(&updated)?;
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = updated;
        Ok(())
    }

    fn snapshot(&self) -> Settings {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
