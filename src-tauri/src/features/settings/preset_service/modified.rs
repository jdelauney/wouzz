// Le suivi du « (modifié) » du préréglage actif : la référence posée au choix (ou au lancement), ce qui est
// en vie aujourd'hui, et le drapeau gardé dans `settings.json`. La bulle caméra et le son du PC sont suivis
// à part depuis le lancement (`LaunchSwitches`) : tant qu'ils ne sont pas touchés, ils ne comptent pas.

use std::sync::PoisonError;

use super::PresetService;
use crate::features::settings::SettingsService;
use crate::features::settings::domain::preset_book::PresetContent;
use crate::features::settings::preset_live::{LaunchSwitches, LiveSettings};

impl PresetService {
    /// Une fois tous les états en place : ce qui est en vie devient la référence du préréglage actif, sauf si
    /// le fichier le disait déjà modifié. La bulle caméra et le son du PC sont ceux du lancement.
    pub fn begin(&self, settings: &SettingsService, live: &LiveSettings) {
        let content = live.read();
        let reference = (!settings.is_preset_modified()).then_some(content);
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = reference;
        *self.launch.lock().unwrap_or_else(PoisonError::into_inner) =
            LaunchSwitches::at_launch(&content);
    }

    /// Le préréglage actif a-t-il des réglages changés depuis qu'il a été posé ? La bulle caméra et le son du
    /// PC non touchés depuis le lancement ne comptent pas. Lecture brève, sans disque.
    pub fn is_modified(&self, live: &LiveSettings) -> bool {
        let observed = self.observe_launch(live);
        let reference = *self.baseline.lock().unwrap_or_else(PoisonError::into_inner);
        reference.is_none_or(|reference| reference != self.keep_untouched(observed, &reference))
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

    /// Lit ce que le créateur voit, et constate les réglages suivis au lancement qu'il vient de changer.
    pub(super) fn observe_launch(&self, live: &LiveSettings) -> PresetContent {
        let content = live.read();
        self.launch
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .observe(&content);
        content
    }

    /// `content`, avec la bulle caméra et le son du PC pris dans `kept` tant qu'ils ne sont pas touchés.
    pub(super) fn keep_untouched(
        &self,
        content: PresetContent,
        kept: &PresetContent,
    ) -> PresetContent {
        let launch = *self.launch.lock().unwrap_or_else(PoisonError::into_inner);
        launch.keep_untouched(content, kept)
    }
}
