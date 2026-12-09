// Les interrupteurs des effets : l'interrupteur général et un interrupteur par effet, lus à chaque image
// par le calque. Ne dépend ni de Windows ni de Tauri ; le préréglage de départ vient de `settings`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::features::settings::Preset;

/// Les effets que le panneau coupe un à un (en plus de l'interrupteur général).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Ring,
    ClickEffects,
    KeyDisplay,
    /// Le projecteur : Ctrl + Maj + S change le même interrupteur que le panneau.
    Spotlight,
    /// La bulle caméra : l'interrupteur est le souhait du créateur, la webcam suit.
    Camera,
}

/// Nombre d'effets, donc d'interrupteurs.
const EFFECT_COUNT: usize = 5;

impl Effect {
    /// Place de l'effet dans la liste des interrupteurs.
    fn index(self) -> usize {
        match self {
            Self::Ring => 0,
            Self::ClickEffects => 1,
            Self::KeyDisplay => 2,
            Self::Spotlight => 3,
            Self::Camera => 4,
        }
    }
}

/// État partagé des effets : le calque le lit à chaque image pour s'afficher ou se masquer.
/// L'interrupteur général et ceux de chaque effet sont indépendants : le général ne réécrit jamais
/// les autres, et un effet est « montré » quand le général ET son interrupteur sont actifs.
/// Tout est atomique, lu sans verrou (le calque lit à 60 i/s). Les interrupteurs par effet ne sont
/// gardés qu'en mémoire : au lancement, le préréglage actif décide.
#[derive(Clone, Debug)]
pub struct EffectsState {
    effects_active: Arc<AtomicBool>,
    switches: Arc<[AtomicBool; EFFECT_COUNT]>,
}

impl EffectsState {
    pub fn new() -> Self {
        Self::with_active(true)
    }

    /// Général au choix, tous les effets actifs.
    pub fn with_active(is_active: bool) -> Self {
        Self::with_switches(is_active, |_| true)
    }

    /// État de départ voulu par le préréglage actif : le général, puis l'anneau, les effets de clic et
    /// l'affichage des touches selon le préréglage. Le projecteur et la bulle caméra démarrent coupés,
    /// quel que soit le préréglage (aucun ne les porte).
    pub fn at_launch(is_active: bool, preset: &Preset) -> Self {
        Self::with_switches(is_active, |effect| match effect {
            Effect::Ring => preset.has_ring,
            Effect::ClickEffects => preset.has_click_effects,
            Effect::KeyDisplay => preset.has_key_display,
            Effect::Spotlight | Effect::Camera => false,
        })
    }

    fn with_switches(is_active: bool, wanted: impl Fn(Effect) -> bool) -> Self {
        let switches = [
            Effect::Ring,
            Effect::ClickEffects,
            Effect::KeyDisplay,
            Effect::Spotlight,
            Effect::Camera,
        ]
        .map(|effect| AtomicBool::new(wanted(effect)));
        Self {
            effects_active: Arc::new(AtomicBool::new(is_active)),
            switches: Arc::new(switches),
        }
    }

    /// L'interrupteur propre à l'effet, quel que soit le général (le panneau le montre grisé).
    pub fn is_switch_on(&self, effect: Effect) -> bool {
        self.switches[effect.index()].load(Ordering::Relaxed)
    }

    /// Inverse l'interrupteur de l'effet d'un seul geste et renvoie son nouvel état.
    pub fn toggle_switch(&self, effect: Effect) -> bool {
        !self.switches[effect.index()].fetch_xor(true, Ordering::Relaxed)
    }

    /// Pose l'interrupteur de l'effet (la bulle qui n'a pas pu s'ouvrir le remet sur coupé).
    pub fn set_switch(&self, effect: Effect, is_on: bool) {
        self.switches[effect.index()].store(is_on, Ordering::Relaxed);
    }

    /// Ce que voit le créateur : général actif ET interrupteur de l'effet actif.
    pub fn shows(&self, effect: Effect) -> bool {
        self.is_active() && self.is_switch_on(effect)
    }

    pub fn is_active(&self) -> bool {
        self.effects_active.load(Ordering::Relaxed)
    }

    /// Allume ou éteint les effets (« Terminer » à l'accueil les allume).
    pub fn set_active(&self, is_active: bool) {
        self.effects_active.store(is_active, Ordering::Relaxed);
    }

    /// Inverse l'état d'un seul geste (sans lecture puis écriture séparées) et renvoie le nouvel état.
    pub fn toggle(&self) -> bool {
        !self.effects_active.fetch_xor(true, Ordering::Relaxed)
    }
}

impl Default for EffectsState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_EFFECTS: [Effect; 5] = [
        Effect::Ring,
        Effect::ClickEffects,
        Effect::KeyDisplay,
        Effect::Spotlight,
        Effect::Camera,
    ];

    #[test]
    fn an_effect_is_shown_only_when_the_general_and_its_switch_are_on() {
        let state = EffectsState::new();
        assert!(state.shows(Effect::ClickEffects));
        state.toggle_switch(Effect::ClickEffects);
        assert!(!state.shows(Effect::ClickEffects));
        // Les autres effets restent montrés.
        assert!(state.shows(Effect::Ring));
        assert!(state.shows(Effect::KeyDisplay));
        state.toggle_switch(Effect::ClickEffects);
        state.set_active(false);
        assert!(!state.shows(Effect::ClickEffects));
    }

    #[test]
    fn all_switches_off_with_the_general_on_shows_nothing_and_keeps_the_general() {
        let state = EffectsState::new();
        for effect in ALL_EFFECTS {
            state.toggle_switch(effect);
        }
        assert!(state.is_active());
        assert!(ALL_EFFECTS.iter().all(|effect| !state.shows(*effect)));
    }

    #[test]
    fn the_general_never_rewrites_the_switches() {
        let state = EffectsState::new();
        state.toggle_switch(Effect::ClickEffects);
        state.toggle();
        state.toggle();
        state.set_active(true);
        assert!(!state.is_switch_on(Effect::ClickEffects));
        assert!(state.is_switch_on(Effect::Ring));
        assert!(state.is_switch_on(Effect::KeyDisplay));
        // Coupé, le général laisse voir les interrupteurs tels quels (le panneau les grise).
        state.set_active(false);
        assert!(!state.is_switch_on(Effect::ClickEffects));
        assert!(state.is_switch_on(Effect::Ring));
    }

    #[test]
    fn launch_follows_the_active_preset() {
        let state = EffectsState::at_launch(true, &Preset::tutorial());
        assert!(state.shows(Effect::Ring));
        assert!(state.shows(Effect::ClickEffects));
        assert!(state.shows(Effect::KeyDisplay));
        // Le projecteur et la bulle caméra démarrent coupés, quel que soit le préréglage.
        assert!(!state.is_switch_on(Effect::Spotlight));
        assert!(!state.is_switch_on(Effect::Camera));

        let mut without_clicks = Preset::tutorial();
        without_clicks.has_click_effects = false;
        let state = EffectsState::at_launch(true, &without_clicks);
        assert!(state.shows(Effect::Ring));
        assert!(!state.shows(Effect::ClickEffects));
        assert!(state.shows(Effect::KeyDisplay));
    }

    /// Ctrl + Maj + S et l'interrupteur « Projecteur » du panneau sont le même interrupteur.
    #[test]
    fn the_spotlight_shortcut_changes_the_spotlight_switch() {
        let state = EffectsState::at_launch(true, &Preset::tutorial());
        assert!(state.toggle_switch(Effect::Spotlight));
        assert!(state.shows(Effect::Spotlight));
        assert!(!state.toggle_switch(Effect::Spotlight));
        assert!(!state.shows(Effect::Spotlight));
    }

    #[test]
    fn the_spotlight_stays_hidden_while_the_general_is_off() {
        let state = EffectsState::at_launch(false, &Preset::tutorial());
        // Le raccourci change l'interrupteur, mais rien ne s'affiche tant que le général est coupé.
        assert!(state.toggle_switch(Effect::Spotlight));
        assert!(state.is_switch_on(Effect::Spotlight));
        assert!(!state.shows(Effect::Spotlight));
        state.set_active(true);
        assert!(state.shows(Effect::Spotlight));
    }

    /// Au lancement, l'effet général est coupé : rien ne s'affiche, mais les interrupteurs suivent le préréglage.
    #[test]
    fn launch_with_effects_off_shows_nothing_and_keeps_the_preset_switches() {
        let state = EffectsState::at_launch(false, &Preset::tutorial());
        assert!(!state.is_active());
        assert!(ALL_EFFECTS.iter().all(|effect| !state.shows(*effect)));
        assert!(state.is_switch_on(Effect::Ring));
        assert!(state.is_switch_on(Effect::KeyDisplay));
        assert!(!state.is_switch_on(Effect::Spotlight));
    }
}
