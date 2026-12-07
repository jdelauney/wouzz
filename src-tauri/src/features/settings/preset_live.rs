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

    /// Pose tous les réglages du préréglage, sauf la bulle caméra (sa fenêtre et sa webcam sont suivies par
    /// le panneau). Les sous-titres ne s'allument que si `can_enable_captions` (modèle présent : sinon la
    /// case ne se coche qu'après son téléchargement) ; ils s'éteignent toujours.
    pub fn apply(&self, content: &PresetContent, can_enable_captions: bool) {
        let switches = &content.effects;
        self.effects.set_switch(Effect::Ring, switches.ring);
        self.effects
            .set_switch(Effect::ClickEffects, switches.click_effects);
        self.effects
            .set_switch(Effect::KeyDisplay, switches.key_display);
        self.effects
            .set_switch(Effect::Spotlight, switches.spotlight);
        self.appearance.replace(&content.appearance);
        self.system_sound.set(content.system_sound);
        if !content.captions || can_enable_captions {
            self.captions.set(content.captions);
        }
    }
}
