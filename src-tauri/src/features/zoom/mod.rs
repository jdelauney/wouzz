// Zoom en direct : Ctrl + Maj + G grossit l'écran entier autour du curseur (API Magnification de
// Windows). Le domaine (grossissement, fondu, décalage) ne dépend pas de Windows ; le fil qui
// applique la transformation est dans `infrastructure`.

use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering,
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use domain::live_zoom::{DEFAULT_LEVEL, snap_level};
use domain::visible_area::ZoomView;
use domain::wheel::{level_after_notches, wheel_notches};

use crate::features::settings::AppearanceState;

pub mod domain {
    pub mod live_zoom;
    pub mod visible_area;
    pub mod wheel;
}

pub mod infrastructure {
    pub mod magnifier;
}

/// Bouton de souris dont l'appui peut être retenu pendant le zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldButton {
    Left,
    Right,
    Middle,
}

impl HeldButton {
    fn bit(self) -> u8 {
        match self {
            Self::Left => 1,
            Self::Right => 2,
            Self::Middle => 4,
        }
    }
}

/// État du zoom en direct, partagé entre le fil du raccourci (qui l'inverse), le fil du grossissement
/// (qui le lit à chaque image) et le hook souris (qui le lit sans verrou). En mémoire seulement :
/// inactif à chaque lancement.
#[derive(Clone, Debug)]
pub struct LiveZoomState {
    is_on: Arc<AtomicBool>,
    /// Vrai tant que l'écran est grossi (fondu de retour compris) : un clic y reste retenu même si
    /// `is_on` est déjà retombé.
    is_magnified: Arc<AtomicBool>,
    /// Boutons dont l'appui a été retenu : leur relâchement le sera aussi.
    held_buttons: Arc<AtomicU8>,
    /// Grossissement visé (`f32` rangé en bits), gardé d'un zoom à l'autre jusqu'à la fermeture.
    target_bits: Arc<AtomicU32>,
    /// Mouvement de molette pas encore complet (moins d'un cran), cumulé pour les molettes de précision.
    wheel_remainder: Arc<AtomicI32>,
    /// Ce que le fil du grossissement affiche à cet instant (`None` : écran normal), pour que
    /// l'enregistrement montre la même zone. Un petit verrou, tenu le temps d'une copie.
    shown: Arc<Mutex<Option<ZoomView>>>,
    /// Ceux qui suivent la vue affichée (la bulle caméra, qui se réduit pendant le zoom) : chacun reçoit
    /// la vue à chaque changement, sans que le fil du grossissement attende rien.
    viewers: Arc<Mutex<Vec<Sender<Option<ZoomView>>>>>,
    /// Les Réglages, d'où vient le grossissement de départ (rubrique Zoom). Absent dans les tests.
    settings: Option<AppearanceState>,
    /// Version des Réglages dont le grossissement de départ a déjà été repris (aucune au départ).
    adopted_version: Arc<AtomicU64>,
    /// Grossissement de départ (en dixièmes) repris la dernière fois : il n'est repris de nouveau
    /// que s'il a changé, pour qu'un autre réglage ne défasse pas le niveau choisi à la molette.
    adopted_start_tenths: Arc<AtomicU16>,
}

impl Default for LiveZoomState {
    fn default() -> Self {
        Self {
            settings: None,
            adopted_version: Arc::new(AtomicU64::new(u64::MAX)),
            // Valeur impossible (le réglage est borné entre 1,5 et 4) : rien n'est repris encore.
            adopted_start_tenths: Arc::new(AtomicU16::new(u16::MAX)),
            is_on: Arc::default(),
            is_magnified: Arc::default(),
            held_buttons: Arc::default(),
            target_bits: Arc::new(AtomicU32::new(DEFAULT_LEVEL.to_bits())),
            wheel_remainder: Arc::default(),
            shown: Arc::default(),
            viewers: Arc::default(),
        }
    }
}

impl LiveZoomState {
    pub fn is_on(&self) -> bool {
        self.is_on.load(Ordering::Relaxed)
    }

    /// Le grossissement de départ vient des Réglages (rubrique Zoom).
    pub fn with_settings(mut self, settings: AppearanceState) -> Self {
        self.settings = Some(settings);
        self
    }

    /// Règle du raccourci : effets coupés, il n'allume rien. Renvoie le nouvel état du zoom.
    /// Un zoom qui démarre reprend le grossissement de départ des Réglages s'ils ont changé depuis
    /// le zoom d'avant : un réglage ne touche jamais un zoom en cours, et la molette garde la main
    /// tant que le réglage ne bouge pas.
    pub fn toggle_if(&self, effects_active: bool) -> bool {
        if !effects_active {
            return self.is_on();
        }
        let is_starting = !self.is_on.fetch_xor(true, Ordering::Relaxed);
        if is_starting {
            self.adopt_start_level();
        }
        is_starting
    }

    /// Prend le grossissement de départ réglé, si le numéro de version des Réglages a changé depuis la
    /// dernière reprise et si c'est bien le grossissement de départ qui a changé (une autre couleur ne
    /// touche pas au niveau choisi à la molette). Le numéro sert de filtre rapide : lecture sans attente,
    /// copie des valeurs seulement quand il a bougé.
    fn adopt_start_level(&self) {
        let Some(settings) = &self.settings else {
            return;
        };
        let version = settings.version();
        if self.adopted_version.swap(version, Ordering::Relaxed) == version {
            return;
        }
        let zoom = settings.current().zoom;
        if self
            .adopted_start_tenths
            .swap(zoom.start_tenths, Ordering::Relaxed)
            != zoom.start_tenths
        {
            self.set_target_level(zoom.start_level());
        }
    }

    /// Arrête le zoom ; renvoie `true` s'il tournait.
    pub fn stop_if_active(&self) -> bool {
        self.is_on.swap(false, Ordering::Relaxed)
    }

    /// Grossissement visé (de 1,5 à 4, par pas de 0,5).
    pub fn target_level(&self) -> f32 {
        f32::from_bits(self.target_bits.load(Ordering::Relaxed))
    }

    /// Change le grossissement visé, ramené à la grille permise.
    pub fn set_target_level(&self, level: f32) {
        self.target_bits
            .store(snap_level(level).to_bits(), Ordering::Relaxed);
    }

    /// Publié par le fil du grossissement à chaque image affichée ; `None` quand l'écran est normal. Les
    /// observateurs ne sont prévenus que si la vue a changé (au repos, rien n'est envoyé).
    pub fn publish_shown(&self, view: Option<ZoomView>) {
        let is_magnified = view.is_some_and(|shown| shown.frame.level > 1.0);
        self.is_magnified.store(is_magnified, Ordering::Relaxed);
        {
            let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
            if *shown == view {
                return;
            }
            *shown = view;
        }
        // Un observateur disparu (récepteur lâché) est retiré ; l'envoi ne bloque jamais.
        self.viewers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|viewer| viewer.send(view).is_ok());
    }

    /// S'abonne aux changements de la vue affichée : le récepteur reçoit chaque nouvelle vue (`None` à
    /// la sortie du zoom). À lire sur un fil à soi, jamais sur le fil principal.
    pub fn watch(&self) -> Receiver<Option<ZoomView>> {
        let (sender, receiver) = mpsc::channel();
        self.viewers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sender);
        receiver
    }

    /// Ce que le zoom montre à cet instant, lu par l'enregistrement à chaque image capturée.
    pub fn shown_view(&self) -> Option<ZoomView> {
        *self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Règle du hook souris, à un mouvement de molette (Ctrl + Maj maintenus, zoom actif) : règle le
    /// grossissement visé par crans entiers. Appelée par le seul fil du hook : pas de course sur le reste.
    pub fn apply_wheel(&self, delta: i32) {
        let (notches, remainder) =
            wheel_notches(self.wheel_remainder.load(Ordering::Relaxed), delta);
        self.wheel_remainder.store(remainder, Ordering::Relaxed);
        if notches != 0 {
            self.set_target_level(level_after_notches(self.target_level(), notches));
        }
    }

    /// Règle du hook souris, à l'appui d'un bouton : zoom actif ou écran encore grossi (fondu de
    /// retour), le clic n'est pas transmis (`true`) et arrête le zoom s'il tournait ; sinon il passe.
    /// Aucun verrou, aucune attente.
    pub fn swallow_press(&self, button: HeldButton) -> bool {
        let was_on = self.stop_if_active();
        if was_on || self.is_magnified.load(Ordering::Relaxed) {
            self.held_buttons.fetch_or(button.bit(), Ordering::Relaxed);
            true
        } else {
            // Un appui transmis : un relâchement retenu jamais arrivé ne doit pas en retenir un autre.
            self.held_buttons
                .fetch_and(!button.bit(), Ordering::Relaxed);
            false
        }
    }

    /// Règle du hook souris, au relâchement : `true` s'il suit un appui retenu (l'application n'a
    /// jamais reçu l'appui, elle ne doit pas recevoir le relâchement).
    pub fn swallow_release(&self, button: HeldButton) -> bool {
        self.held_buttons
            .fetch_and(!button.bit(), Ordering::Relaxed)
            & button.bit()
            != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shortcut_toggles_the_zoom_when_effects_are_active() {
        let state = LiveZoomState::default();
        assert!(state.toggle_if(true));
        assert!(!state.toggle_if(true));
    }

    #[test]
    fn the_shortcut_zooms_nothing_when_effects_are_off() {
        let state = LiveZoomState::default();
        assert!(!state.toggle_if(false));
        assert!(!state.is_on());
    }

    #[test]
    fn a_press_passes_when_the_zoom_is_off() {
        let state = LiveZoomState::default();
        assert!(!state.swallow_press(HeldButton::Left));
        assert!(!state.swallow_release(HeldButton::Left));
    }

    #[test]
    fn a_press_stops_the_zoom_and_is_kept_with_its_release() {
        let state = LiveZoomState::default();
        state.toggle_if(true);
        assert!(state.swallow_press(HeldButton::Left));
        assert!(!state.is_on());
        assert!(state.swallow_release(HeldButton::Left));
        assert!(!state.swallow_release(HeldButton::Left));
    }

    fn view_at(level: f32) -> ZoomView {
        use domain::live_zoom::{ScreenRect, ZoomFrame};
        ZoomView {
            frame: ZoomFrame {
                level,
                offset_x: 0,
                offset_y: 0,
            },
            screen: ScreenRect {
                left: 0,
                top: 0,
                right: 100,
                bottom: 100,
            },
        }
    }

    #[test]
    fn a_press_during_the_fade_back_is_kept_with_its_release() {
        let state = LiveZoomState::default();
        state.toggle_if(true);
        state.publish_shown(Some(view_at(1.4)));
        // Le premier clic arrête le zoom ; le second tombe pendant le fondu de retour.
        assert!(state.swallow_press(HeldButton::Left));
        assert!(state.swallow_release(HeldButton::Left));
        assert!(state.swallow_press(HeldButton::Left));
        assert!(state.swallow_release(HeldButton::Left));
        // Écran revenu à la normale : le clic passe.
        state.publish_shown(None);
        assert!(!state.swallow_press(HeldButton::Left));
    }

    #[test]
    fn a_passed_press_clears_a_kept_release_that_never_came() {
        let state = LiveZoomState::default();
        state.toggle_if(true);
        assert!(state.swallow_press(HeldButton::Left));
        // Le relâchement n'est jamais arrivé ; l'écran est normal, l'appui suivant passe.
        assert!(!state.swallow_press(HeldButton::Left));
        assert!(!state.swallow_release(HeldButton::Left));
    }

    #[test]
    fn only_the_kept_button_has_its_release_kept() {
        let state = LiveZoomState::default();
        state.toggle_if(true);
        assert!(state.swallow_press(HeldButton::Right));
        assert!(!state.swallow_release(HeldButton::Left));
        assert!(state.swallow_release(HeldButton::Right));
    }

    #[test]
    fn the_wheel_steps_the_target_and_it_is_kept_after_the_zoom_stops() {
        let state = LiveZoomState::default();
        state.toggle_if(true);
        state.apply_wheel(120);
        assert_eq!(state.target_level(), 2.5);
        state.stop_if_active();
        assert_eq!(state.target_level(), 2.5);
        state.apply_wheel(-240);
        assert_eq!(state.target_level(), 1.5);
    }

    #[test]
    fn small_wheel_moves_add_up_in_the_state() {
        let state = LiveZoomState::default();
        state.apply_wheel(60);
        assert_eq!(state.target_level(), 2.0);
        state.apply_wheel(60);
        assert_eq!(state.target_level(), 2.5);
    }

    #[test]
    fn the_shown_view_is_shared_between_clones_and_cleared() {
        use domain::live_zoom::{ScreenRect, ZoomFrame};
        let state = LiveZoomState::default();
        assert_eq!(state.shown_view(), None);
        let view = ZoomView {
            frame: ZoomFrame {
                level: 2.0,
                offset_x: 10,
                offset_y: 20,
            },
            screen: ScreenRect {
                left: 0,
                top: 0,
                right: 100,
                bottom: 100,
            },
        };
        state.clone().publish_shown(Some(view));
        assert_eq!(state.shown_view(), Some(view));
        state.publish_shown(None);
        assert_eq!(state.shown_view(), None);
    }

    #[test]
    fn a_new_zoom_starts_at_the_level_set_in_the_settings_and_the_wheel_keeps_the_hand() {
        use crate::features::settings::domain::appearance::{Appearance, Setting, SettingValue};
        let settings = AppearanceState::new(Appearance::tutorial());
        let state = LiveZoomState::default().with_settings(settings.clone());
        state.toggle_if(true);
        assert_eq!(state.target_level(), 2.0);

        settings
            .apply(Setting::ZoomStart, &SettingValue::Number(30))
            .unwrap();
        assert_eq!(
            state.target_level(),
            2.0,
            "le zoom en cours n'est pas touché"
        );
        state.toggle_if(true);
        state.toggle_if(true);
        assert_eq!(state.target_level(), 3.0, "le zoom suivant part à 3×");

        state.apply_wheel(120);
        state.toggle_if(true);
        state.toggle_if(true);
        assert_eq!(
            state.target_level(),
            3.5,
            "réglage inchangé : la molette garde la main"
        );
    }

    #[test]
    fn a_colour_change_keeps_the_level_set_with_the_wheel() {
        use crate::features::settings::domain::appearance::{Appearance, Setting, SettingValue};
        let settings = AppearanceState::new(Appearance::tutorial());
        let state = LiveZoomState::default().with_settings(settings.clone());
        state.toggle_if(true);
        state.apply_wheel(120);
        assert_eq!(state.target_level(), 2.5);
        state.stop_if_active();

        let before = settings.version();
        settings
            .apply(Setting::RingColor, &SettingValue::Choice("bleu".into()))
            .unwrap();
        assert_ne!(settings.version(), before, "la couleur a bien changé");
        state.toggle_if(true);
        assert_eq!(
            state.target_level(),
            2.5,
            "couleur changée, départ inchangé : la molette garde la main"
        );
    }

    #[test]
    fn a_watcher_hears_each_change_of_the_view_once() {
        let state = LiveZoomState::default();
        let watcher = state.watch();
        state.publish_shown(None);
        state.publish_shown(Some(view_at(2.0)));
        state.publish_shown(Some(view_at(2.0)));
        state.publish_shown(None);
        assert_eq!(watcher.try_recv(), Ok(Some(view_at(2.0))));
        assert_eq!(watcher.try_recv(), Ok(None));
        assert!(watcher.try_recv().is_err());
    }

    #[test]
    fn a_dropped_watcher_is_forgotten() {
        let state = LiveZoomState::default();
        drop(state.watch());
        state.publish_shown(Some(view_at(2.0)));
        assert!(state.viewers.lock().unwrap().is_empty());
    }

    #[test]
    fn the_target_level_starts_at_two_and_is_snapped() {
        let state = LiveZoomState::default();
        assert_eq!(state.target_level(), 2.0);
        state.set_target_level(7.0);
        assert_eq!(state.target_level(), 4.0);
    }
}
