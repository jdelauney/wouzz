// Les réglages « en vie » qu'un préréglage décrit : interrupteurs d'effet, apparence, son du PC et
// sous-titres. Un seul chemin les lit (pour enregistrer ou comparer) et un seul les pose (pour choisir un
// préréglage), quel que soit l'endroit du choix (panneau, liste des Réglages, lancement).
// Rien ici ne touche au disque, à une fenêtre ni à la webcam : seulement des états partagés, déjà
// atomiques ou à verrou bref. La bulle caméra (fenêtre, webcam) est suivie à part par le panneau.

use super::domain::appearance_state::AppearanceState;
use super::domain::preset_book::{EffectSwitches, PresetContent};
use crate::features::captions::CaptionOption;
use crate::features::overlay::{Effect, EffectsState};
use crate::features::recording::SystemSoundOption;

/// Les états partagés qu'un préréglage règle. Clonable : les copies montrent les mêmes valeurs.
#[derive(Clone)]
pub struct LiveSettings {
    pub effects: EffectsState,
    pub system_sound: SystemSoundOption,
    pub captions: CaptionOption,
    pub appearance: AppearanceState,
}

impl LiveSettings {
    /// Ce que le créateur voit et entend à cet instant, dans la forme d'un préréglage.
    pub fn read(&self) -> PresetContent {
        PresetContent {
            effects: EffectSwitches {
                ring: self.effects.is_switch_on(Effect::Ring),
                click_effects: self.effects.is_switch_on(Effect::ClickEffects),
                key_display: self.effects.is_switch_on(Effect::KeyDisplay),
                spotlight: self.effects.is_switch_on(Effect::Spotlight),
                camera: self.effects.is_switch_on(Effect::Camera),
            },
            appearance: self.appearance.current(),
            system_sound: self.system_sound.is_enabled(),
            captions: self.captions.is_enabled(),
        }
    }

    /// Pose les quatre interrupteurs d'effet d'un préréglage (la bulle caméra n'en fait pas partie). Le
    /// lancement et le choix passent tous deux par ici : un seul chemin pour ces interrupteurs.
    pub fn apply_effect_switches(effects: &EffectsState, switches: &EffectSwitches) {
        effects.set_switch(Effect::Ring, switches.ring);
        effects.set_switch(Effect::ClickEffects, switches.click_effects);
        effects.set_switch(Effect::KeyDisplay, switches.key_display);
        effects.set_switch(Effect::Spotlight, switches.spotlight);
    }

    /// Pose tous les réglages du préréglage, sauf la bulle caméra (sa fenêtre et sa webcam sont suivies par
    /// le panneau). Les sous-titres ne s'allument que si `can_enable_captions` (modèle présent : sinon la
    /// case ne se coche qu'après son téléchargement) ; ils s'éteignent toujours.
    pub fn apply(&self, content: &PresetContent, can_enable_captions: bool) {
        Self::apply_effect_switches(&self.effects, &content.effects);
        self.appearance.replace(&content.appearance);
        self.system_sound.set(content.system_sound);
        if !content.captions || can_enable_captions {
            self.captions.set(content.captions);
        }
    }
}

/// La bulle caméra et le son du PC tels qu'ils étaient au lancement. La règle de lancement les coupe : tant
/// que le créateur ne les a pas changés (ou qu'il n'a pas choisi un préréglage), leur valeur ne compte pas
/// comme un réglage. `Some(valeur de lancement)` : pas encore touché ; `None` : touché.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LaunchSwitches {
    camera: Option<bool>,
    system_sound: Option<bool>,
}

impl LaunchSwitches {
    /// Les valeurs lues au lancement : rien n'a encore été touché.
    pub fn at_launch(content: &PresetContent) -> Self {
        Self {
            camera: Some(content.effects.camera),
            system_sound: Some(content.system_sound),
        }
    }

    /// Un réglage qui diffère de sa valeur de lancement a été touché : il compte désormais.
    pub fn observe(&mut self, content: &PresetContent) {
        if self
            .camera
            .is_some_and(|launch| launch != content.effects.camera)
        {
            self.camera = None;
        }
        if self
            .system_sound
            .is_some_and(|launch| launch != content.system_sound)
        {
            self.system_sound = None;
        }
    }

    /// `content`, avec la bulle caméra et le son du PC pris dans `kept` tant qu'ils ne sont pas touchés.
    pub fn keep_untouched(self, mut content: PresetContent, kept: &PresetContent) -> PresetContent {
        if self.camera.is_some() {
            content.effects.camera = kept.effects.camera;
        }
        if self.system_sound.is_some() {
            content.system_sound = kept.system_sound;
        }
        content
    }

    /// La bulle caméra s'est arrêtée à `is_on` sans que le créateur la touche (webcam absente, débranchée,
    /// refusée ou occupée) : elle redevient « non touchée » à sa position réelle. Le son du PC n'est pas
    /// concerné, et le préréglage n'est pas déplacé.
    pub fn settle_camera(&mut self, is_on: bool) {
        self.camera = Some(is_on);
    }
}
