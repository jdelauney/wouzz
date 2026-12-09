// La fenêtre de la bulle pendant le zoom en direct : réduite et déplacée pour que la loupe de Windows la
// ramène à sa taille et sa place normales (règle : `domain::bubble_zoom`). Ce fichier garde ce que le zoom
// a changé (le rectangle normal, celui qui est posé, la dernière découpe) et pose la fenêtre.
//
// Verrou : l'état est tenu pendant que la fenêtre est posée, ce qui attend le fil principal. Le fil
// principal n'y touche donc jamais (il lit seulement `is_engaged`, atomique).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tauri::WebviewWindow;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};

use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::domain::bubble_zoom::{WindowRect, compensated_window};
use crate::features::camera::infrastructure::bubble_region::{clear_shape, make_shape};
use crate::features::zoom::domain::visible_area::ZoomView;

/// La découpe de la fenêtre : selon la forme (avec la marge d'ombre), ou aucune (plein écran).
#[derive(Clone, Copy)]
pub(super) enum Cut {
    Shape { shape: BubbleShape, margin: i32 },
    Clear,
}

impl Cut {
    /// La marge d'ombre autour de la bulle dans la fenêtre (0 sans découpe).
    fn margin(self) -> i32 {
        match self {
            Self::Shape { margin, .. } => margin,
            Self::Clear => 0,
        }
    }
}

#[derive(Default)]
struct Slot {
    /// Ce que le zoom montre maintenant.
    view: Option<ZoomView>,
    /// La dernière découpe demandée pour la fenêtre (`None` : pas de fenêtre posée).
    cut: Option<Cut>,
    /// Le rectangle normal de la fenêtre tant qu'elle est réduite par le zoom (`None` : fenêtre normale).
    normal: Option<WindowRect>,
    /// Le rectangle réduit réellement posé : rien ne bouge tant qu'il ne change pas.
    applied: Option<WindowRect>,
}

/// Le zoom vu de la fenêtre de la bulle. Les copies partagent le même état.
#[derive(Clone, Default)]
pub(super) struct ZoomCompensation {
    slot: Arc<Mutex<Slot>>,
    /// Vrai de la première pose réduite jusqu'au retour à la taille normale : les déplacements de la
    /// fenêtre sont alors les nôtres, jamais un glisser du créateur.
    is_engaged: Arc<AtomicBool>,
    /// La fenêtre a été détruite : le prochain accès à l'état l'efface. Un simple drapeau, pour que la
    /// fermeture (qui peut tourner sur le fil principal, à la sortie) n'attende jamais le verrou.
    is_stale: Arc<AtomicBool>,
}

impl ZoomCompensation {
    pub(super) fn is_engaged(&self) -> bool {
        self.is_engaged.load(Ordering::SeqCst)
    }

    /// Le rectangle normal de la fenêtre tant qu'elle est réduite ; `None` si elle est à sa taille normale
    /// (sa place se lit alors sur la fenêtre elle-même).
    pub(super) fn normal_rect(&self) -> Option<WindowRect> {
        self.slot().normal
    }

    /// La fenêtre est détruite ou va être recréée : rien ne reste de la précédente. Sans attendre le verrou.
    pub(super) fn reset(&self) {
        self.is_engaged.store(false, Ordering::SeqCst);
        self.is_stale.store(true, Ordering::SeqCst);
    }

    /// Le zoom a changé : la fenêtre est réduite et déplacée, ou rendue à sa taille normale. Ne fait rien
    /// si le rectangle posé est déjà le bon. À appeler sur un fil à part.
    pub(super) fn follow(
        &self,
        window: Option<&WebviewWindow>,
        view: Option<ZoomView>,
    ) -> Result<(), String> {
        let mut slot = self.slot();
        slot.view = view;
        let (Some(window), Some(cut)) = (window, slot.cut) else {
            return Ok(());
        };
        let Some(normal) = slot.normal.or_else(|| current_rect(window)) else {
            return Ok(());
        };
        if slot.normal.is_none() && compensated_window(normal, cut.margin(), view) == normal {
            return Ok(());
        }
        self.settle(&mut slot, window, (normal, cut), || {
            put_window(window, normal, cut)
        })
    }

    /// Pose la fenêtre à son rectangle normal `rect`, réduit si le zoom grossit l'écran qui la porte.
    /// `plain` pose la fenêtre normale (sans zoom).
    pub(super) fn place(
        &self,
        window: &WebviewWindow,
        rect: WindowRect,
        cut: Cut,
        plain: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let mut slot = self.slot();
        slot.cut = Some(cut);
        self.settle(&mut slot, window, (rect, cut), plain)
    }

    fn settle(
        &self,
        slot: &mut Slot,
        window: &WebviewWindow,
        (rect, cut): (WindowRect, Cut),
        plain: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let target = compensated_window(rect, cut.margin(), slot.view);
        if target == rect {
            plain()?;
            (slot.normal, slot.applied) = (None, None);
            self.is_engaged.store(false, Ordering::SeqCst);
            return Ok(());
        }
        if slot.normal == Some(rect) && slot.applied == Some(target) {
            return Ok(());
        }
        // Posé avant la fenêtre : ses déplacements ne sont pas ceux du créateur.
        self.is_engaged.store(true, Ordering::SeqCst);
        slot.normal = Some(rect);
        put_window(window, target, cut)?;
        slot.applied = Some(target);
        Ok(())
    }

    fn slot(&self) -> MutexGuard<'_, Slot> {
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_stale.swap(false, Ordering::SeqCst) {
            // Le zoom en cours reste connu : une bulle rouverte pendant le zoom est réduite aussitôt.
            *slot = Slot {
                view: slot.view,
                ..Slot::default()
            };
        }
        slot
    }
}

/// Où est la fenêtre maintenant (pixels physiques du bureau).
pub(super) fn current_rect(window: &WebviewWindow) -> Option<WindowRect> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    Some(WindowRect {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}

/// Pose la fenêtre à ce rectangle sans l'activer ni toucher à son ordre, puis refait sa découpe.
fn put_window(window: &WebviewWindow, rect: WindowRect, cut: Cut) -> Result<(), String> {
    let handle = window
        .hwnd()
        .map_err(|error| format!("poignée de la bulle caméra : {error}"))?;
    let (width, height) = (rect.width as i32, rect.height as i32);
    // SAFETY : la fenêtre appartient à Tauri et reste valide le temps de l'appel ; aucun pointeur.
    unsafe {
        SetWindowPos(
            HWND(handle.0),
            None,
            rect.x,
            rect.y,
            width,
            height,
            SWP_NOACTIVATE | SWP_NOZORDER,
        )
    }
    .map_err(|error| format!("pose de la bulle caméra pendant le zoom : {error}"))?;
    match cut {
        Cut::Shape { shape, margin } => make_shape(window, (width, height), margin, shape),
        Cut::Clear => clear_shape(window),
    }
}
