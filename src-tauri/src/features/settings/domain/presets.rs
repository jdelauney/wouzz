// Les préréglages de Wouzz : des ensembles nommés de réglages appliqués d'un clic. Ils sont écrits
// dans le code (pas dans le fichier de réglages) : un fichier abîmé ne peut donc pas les défaire.

use super::appearance::Appearance;
use super::preset_book::{EffectSwitches, PresetContent};
use crate::features::recording::domain::video_format::{FRAME_RATE, OUTPUT_HEIGHT};

/// Nom du préréglage proposé à la première utilisation, tel qu'il est écrit dans les réglages.
pub const TUTORIAL_PRESET_NAME: &str = "Tutoriel";

/// Ce qu'un préréglage active : les effets, la voix et la qualité de l'enregistrement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    pub name: &'static str,
    pub has_ring: bool,
    pub has_click_effects: bool,
    pub has_key_display: bool,
    pub has_microphone: bool,
    pub video_height: u32,
    pub frame_rate: u32,
}

impl Preset {
    /// « Tutoriel » : anneau, effets de clic, affichage des touches et micro, en 1080p à 30 i/s
    /// (la qualité de l'enregistrement, lue dans son module pour ne pas la dupliquer).
    pub fn tutorial() -> Self {
        Self {
            name: TUTORIAL_PRESET_NAME,
            has_ring: true,
            has_click_effects: true,
            has_key_display: true,
            has_microphone: true,
            video_height: OUTPUT_HEIGHT,
            frame_rate: FRAME_RATE,
        }
    }

    /// Les réglages d'apparence du préréglage : ce à quoi « Rétablir » revient, et ce que prend un
    /// fichier sans `appearance`. Un seul préréglage existe : ce sont les valeurs du « Tutoriel ».
    pub fn appearance(&self) -> Appearance {
        Appearance::tutorial()
    }

    /// Tout ce que « Tutoriel » règle, dans la forme d'un préréglage du créateur : sert à le choisir comme
    /// les autres. Projecteur, bulle caméra, son du PC et sous-titres y sont coupés.
    pub fn content(&self) -> PresetContent {
        PresetContent {
            effects: EffectSwitches {
                ring: self.has_ring,
                click_effects: self.has_click_effects,
                key_display: self.has_key_display,
                spotlight: false,
                camera: false,
            },
            appearance: self.appearance(),
            system_sound: false,
            captions: false,
        }
    }

    /// Le préréglage de ce nom, ou rien si le nom est inconnu (réglages modifiés à la main).
    pub fn named(name: &str) -> Option<Self> {
        match name {
            TUTORIAL_PRESET_NAME => Some(Self::tutorial()),
            _ => None,
        }
    }

    /// Les effets sont montrés dès qu'au moins un effet du préréglage est actif.
    pub fn has_effects(&self) -> bool {
        self.has_ring || self.has_click_effects || self.has_key_display
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_enables_everything_in_1080p() {
        let preset = Preset::tutorial();
        assert!(preset.has_ring && preset.has_click_effects && preset.has_key_display);
        assert!(preset.has_microphone && preset.has_effects());
        assert_eq!((preset.video_height, preset.frame_rate), (1080, 30));
    }

    #[test]
    fn tutorial_content_has_its_three_effects_and_nothing_else() {
        let content = Preset::tutorial().content();
        assert!(
            content.effects.ring && content.effects.click_effects && content.effects.key_display
        );
        assert!(!content.effects.spotlight && !content.effects.camera);
        assert!(!content.system_sound && !content.captions);
    }

    #[test]
    fn unknown_name_gives_no_preset() {
        assert_eq!(Preset::named("Tutoriel"), Some(Preset::tutorial()));
        assert_eq!(Preset::named("tutoriel "), None);
    }
}
