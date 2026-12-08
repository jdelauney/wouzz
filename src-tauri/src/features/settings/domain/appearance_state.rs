// Les réglages d'apparence en cours, partagés entre les Réglages (qui les changent) et le calque
// d'effets (qui les relit). Le calque tourne à 60 images par seconde : il lit seulement le numéro de
// version, sans verrou, et ne relit les valeurs que quand ce numéro a changé.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::appearance::{Appearance, Section, Setting, SettingRefused, SettingValue};
use crate::features::overlay::domain::annotation_shape::AnnotationShape;

#[derive(Debug)]
struct Shared {
    /// Augmente à chaque changement réel de valeur, jamais quand une valeur est redite à l'identique.
    version: AtomicU64,
    values: Mutex<Appearance>,
}

/// Une copie est gardée par le service des réglages, une autre par le calque : toutes montrent les mêmes valeurs.
#[derive(Clone, Debug)]
pub struct AppearanceState {
    shared: Arc<Shared>,
}

impl AppearanceState {
    pub fn new(appearance: Appearance) -> Self {
        Self {
            shared: Arc::new(Shared {
                version: AtomicU64::new(0),
                values: Mutex::new(appearance),
            }),
        }
    }

    /// Le numéro de la version courante, lu sans verrou.
    pub fn version(&self) -> u64 {
        self.shared.version.load(Ordering::Acquire)
    }

    /// Les valeurs courantes. Le verrou n'est tenu que le temps d'une copie.
    pub fn current(&self) -> Appearance {
        *self
            .shared
            .values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Applique un réglage (borné par le cœur) ; rend les valeurs qui en résultent.
    pub fn apply(
        &self,
        setting: Setting,
        value: &SettingValue,
    ) -> Result<Appearance, SettingRefused> {
        self.change(|appearance| setting.apply(appearance, value))
    }

    /// La forme du prochain trait vient d'être choisie ailleurs que dans les Réglages (touches 1 à 6) :
    /// les Réglages et les préréglages montrent la même.
    pub fn set_annotation_shape(&self, shape: AnnotationShape) {
        let _ = self.change(|appearance| {
            appearance.annotations.shape = shape;
            Ok(())
        });
    }

    /// Ramène une rubrique, et elle seule, aux valeurs du « Tutoriel » ; rend les valeurs qui en résultent.
    pub fn reset(&self, section: Section) -> Appearance {
        self.change(|appearance| {
            appearance.reset(section);
            Ok(())
        })
        .unwrap_or_else(|SettingRefused| self.current())
    }

    /// Ramène une rubrique, et elle seule, aux valeurs de `source` (le préréglage actif).
    pub fn reset_to(&self, section: Section, source: &Appearance) -> Appearance {
        self.change(|appearance| {
            appearance.reset_to(section, source);
            Ok(())
        })
        .unwrap_or_else(|SettingRefused| self.current())
    }

    /// Remplace tous les réglages d'un coup (choix d'un préréglage) ; rend les valeurs qui en résultent.
    pub fn replace(&self, source: &Appearance) -> Appearance {
        self.change(|appearance| {
            *appearance = *source;
            Ok(())
        })
        .unwrap_or_else(|SettingRefused| self.current())
    }

    fn change(
        &self,
        edit: impl FnOnce(&mut Appearance) -> Result<(), SettingRefused>,
    ) -> Result<Appearance, SettingRefused> {
        let mut values = self
            .shared
            .values
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut edited = *values;
        edit(&mut edited)?;
        if edited != *values {
            *values = edited;
            // Le numéro monte sous le verrou : un lecteur qui le voit changer trouve déjà la valeur.
            self.shared.version.fetch_add(1, Ordering::Release);
        }
        Ok(edited)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_moves_only_when_a_value_changes() {
        let state = AppearanceState::new(Appearance::tutorial());
        let first = state.version();

        state
            .apply(Setting::RingSize, &SettingValue::Number(56))
            .unwrap();
        assert_eq!(state.version(), first, "même valeur : rien ne change");

        state
            .apply(Setting::RingSize, &SettingValue::Number(32))
            .unwrap();
        assert_eq!(state.version(), first + 1);
        assert_eq!(state.current().ring.size, 32);
    }

    #[test]
    fn refused_setting_keeps_values_and_version() {
        let state = AppearanceState::new(Appearance::tutorial());
        let refused = state.apply(Setting::RingColor, &SettingValue::Number(1));
        assert!(refused.is_err());
        assert_eq!(
            (state.version(), state.current()),
            (0, Appearance::tutorial())
        );
    }

    #[test]
    fn copies_see_the_same_values() {
        let state = AppearanceState::new(Appearance::tutorial());
        let reader = state.clone();
        state
            .apply(Setting::RingOpacity, &SettingValue::Number(40))
            .unwrap();
        assert_eq!(reader.current().ring.opacity, 40);
    }
}
