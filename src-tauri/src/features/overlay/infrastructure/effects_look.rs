// Les réglages des clics, des touches et du projecteur dans le calque : relus seulement quand le numéro de
// version des réglages d'apparence a changé (lu sans verrou), jamais à chaque image. Méthodes de
// `OverlayLoop` (`overlay_window`), rangées ici pour garder `overlay_window` court.

use super::overlay_window::OverlayLoop;
use crate::features::overlay::domain::spotlight::Spotlight;
use crate::features::settings::AppearanceState;
use crate::features::settings::domain::appearance::ClicksAppearance;

/// Ce que le calque retient des réglages pour les ondes de clic ; le bandeau des touches, lui, garde
/// ses propres réglages (`KeysBannerLayer::apply`).
pub(super) struct EffectsLook {
    /// Version des réglages d'apparence dont ces valeurs sont tirées.
    version: u64,
    pub(super) clicks: ClicksAppearance,
}

impl EffectsLook {
    pub(super) fn new(version: u64, clicks: ClicksAppearance) -> Self {
        Self { version, clicks }
    }
}

impl OverlayLoop {
    /// Relit les réglages des clics, des touches et du projecteur si les Réglages les ont changés depuis
    /// l'image précédente. Une onde déjà née garde les siens ; la suivante prend les nouveaux.
    pub(super) fn refresh_layers_look(&mut self, appearance: &AppearanceState) {
        let version = appearance.version();
        if version == self.look.version {
            return;
        }
        let current = appearance.current();
        self.look = EffectsLook::new(version, current.clicks);
        self.keys.apply(current.keys);
        self.spotlight
            .set_spotlight(Spotlight::from_appearance(&current.spotlight));
    }
}
