// Le lien entre la forme des annotations des Réglages (et des préréglages) et celle des touches 1 à 6 :
// une seule valeur vue partout. Les Réglages ou un préréglage changent la forme : le calque la reprend
// pour le prochain trait. Une touche la change : les Réglages la montrent aussitôt, et au relâchement du
// raccourci le cœur est prévenu une seule fois, pour la garder (l'écriture disque n'est jamais ici).
// Pur calcul sur des états partagés, sans Windows : se teste sans écran.

use super::annotation_shape::AnnotationShape;
use crate::features::overlay::AnnotationsState;
use crate::features::settings::AppearanceState;

/// Prévenu quand une forme choisie aux touches est à garder. Il ne bloque jamais : il passe la main à un
/// autre fil.
pub type ShapeKeeper = Box<dyn Fn() + Send>;

pub struct ShapeLink {
    state: AnnotationsState,
    appearance: AppearanceState,
    /// Version des réglages lue en dernier (lue sans verrou à chaque image).
    version: u64,
    /// La forme que les Réglages montrent : sert à reconnaître ce qui vient des touches.
    applied: AnnotationShape,
    /// Une touche a changé la forme depuis le dernier relâchement.
    to_keep: bool,
    keeper: ShapeKeeper,
}

impl ShapeLink {
    /// Au lancement, la forme gardée dans les réglages devient celle du calque.
    pub fn new(state: AnnotationsState, appearance: AppearanceState, keeper: ShapeKeeper) -> Self {
        let version = appearance.version();
        let applied = appearance.current().annotations.shape;
        state.set_shape(applied);
        Self {
            state,
            appearance,
            version,
            applied,
            to_keep: false,
            keeper,
        }
    }

    /// Une image : si les Réglages ou un préréglage ont posé une autre forme, le calque la prend.
    pub fn follow_appearance(&mut self) {
        let version = self.appearance.version();
        if version == self.version {
            return;
        }
        self.version = version;
        let shape = self.appearance.current().annotations.shape;
        if shape != self.applied {
            self.applied = shape;
            self.state.set_shape(shape);
        }
    }

    /// Le calque voit la forme de l'état : si elle n'est pas celle des Réglages, une touche l'a choisie.
    /// Les Réglages la montrent aussitôt ; elle sera gardée au relâchement.
    pub fn follow_keys(&mut self) {
        let shape = self.state.shape();
        if shape != self.applied {
            self.applied = shape;
            self.appearance.set_annotation_shape(shape);
            self.to_keep = true;
        }
    }

    /// Le maintien s'arrête : une forme choisie aux touches est confiée à celui qui la garde.
    pub fn end_hold(&mut self) {
        self.follow_keys();
        if self.to_keep {
            self.to_keep = false;
            (self.keeper)();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::settings::domain::appearance::Appearance;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn link_with(appearance: AppearanceState) -> (ShapeLink, AnnotationsState, Arc<AtomicUsize>) {
        let state = AnnotationsState::default();
        let kept = Arc::new(AtomicUsize::new(0));
        let counter = kept.clone();
        let keeper = Box::new(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });
        (
            ShapeLink::new(state.clone(), appearance, keeper),
            state,
            kept,
        )
    }

    #[test]
    fn the_saved_shape_is_taken_at_launch() {
        let mut saved = Appearance::tutorial();
        saved.annotations.shape = AnnotationShape::Ellipse;
        let (_link, state, _kept) = link_with(AppearanceState::new(saved));
        assert_eq!(state.shape(), AnnotationShape::Ellipse);
    }

    #[test]
    fn a_shape_chosen_in_the_settings_reaches_the_layer() {
        let appearance = AppearanceState::new(Appearance::tutorial());
        let (mut link, state, kept) = link_with(appearance.clone());
        appearance.set_annotation_shape(AnnotationShape::Arrow);
        link.follow_appearance();
        assert_eq!(state.shape(), AnnotationShape::Arrow);
        link.end_hold();
        assert_eq!(kept.load(Ordering::Relaxed), 0, "rien à garder de plus");
    }

    #[test]
    fn a_key_shape_reaches_the_settings_and_is_kept_once_at_release() {
        let appearance = AppearanceState::new(Appearance::tutorial());
        let (mut link, state, kept) = link_with(appearance.clone());
        state.set_shape(AnnotationShape::Rectangle);
        link.follow_keys();
        link.follow_appearance();
        assert_eq!(
            appearance.current().annotations.shape,
            AnnotationShape::Rectangle
        );
        assert_eq!(state.shape(), AnnotationShape::Rectangle);
        assert_eq!(kept.load(Ordering::Relaxed), 0, "pas avant le relâchement");
        link.end_hold();
        link.end_hold();
        assert_eq!(kept.load(Ordering::Relaxed), 1);
    }
}
