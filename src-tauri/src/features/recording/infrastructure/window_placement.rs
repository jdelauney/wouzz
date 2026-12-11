// Pose d'une fenêtre de contrôle sur l'écran enregistré : protégée de la capture, réglée, puis placée
// en pixels physiques. Appelée par `control_windows` avant que la fenêtre ne soit montrée.

use tauri::{Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE};

use super::capture_protection::capture_protection_enabled;
use super::control_windows::{Anchor, WindowSpec};

/// Pose (ou repose) la protection de la capture, puis relit l'état : une erreur au moindre doute.
/// Le prompteur la rappelle après un passage en plein écran : la fenêtre ne doit jamais être filmée.
pub(crate) fn ensure_protected(window: &WebviewWindow) -> Result<(), String> {
    let protected = capture_protection_enabled();
    window
        .set_content_protected(protected)
        .map_err(|error| format!("protection de la capture refusée : {error}"))?;
    // `tao` ignore la réponse de Windows : on relit l'état, sinon un refus passerait inaperçu.
    if protected && !is_hidden_from_capture(window) {
        return Err("protection de la capture non appliquée par Windows".to_string());
    }
    Ok(())
}

/// Protège la fenêtre de la capture, règle son comportement et la pose sur l'écran.
pub(super) fn protect_and_place(
    window: &WebviewWindow,
    spec: &WindowSpec,
    monitor: &Monitor,
) -> Result<(), String> {
    ensure_protected(window)?;
    if !spec.is_interactive {
        window
            .set_ignore_cursor_events(true)
            .map_err(|error| error.to_string())?;
    }
    place(window, spec, monitor).map_err(|error| error.to_string())
}

/// Vrai si Windows exclut bien la fenêtre de la capture ; faux au moindre doute (fail-closed).
fn is_hidden_from_capture(window: &WebviewWindow) -> bool {
    // Tauri rend un `HWND` d'une autre version de `windows` : on le refait depuis le pointeur brut.
    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let hwnd = HWND(handle.0);
    let mut affinity = 0_u32;
    // SAFETY : `hwnd` est celui d'une fenêtre vivante de Wouzz ; `affinity` est écrit avant retour.
    let read = unsafe { GetWindowDisplayAffinity(hwnd, &mut affinity) };
    read.is_ok() && is_excluded_from_capture(affinity)
}

/// Décision pure : seule l'affinité « exclue de la capture » protège (le noir `WDA_MONITOR` ou
/// l'absence d'affinité laissent la fenêtre visible dans la vidéo ou la noircissent).
fn is_excluded_from_capture(affinity: u32) -> bool {
    affinity == WDA_EXCLUDEFROMCAPTURE.0
}

/// Pose la fenêtre en pixels physiques : centrée sur la zone de travail (hors barre des tâches) ou en
/// haut de l'écran. Position avant et après la taille : un écran d'une autre échelle peut la changer.
fn place(window: &WebviewWindow, spec: &WindowSpec, monitor: &Monitor) -> tauri::Result<()> {
    let scale = monitor.scale_factor();
    let size = PhysicalSize::new(
        (spec.width * scale).round() as u32,
        (spec.height * scale).round() as u32,
    );
    let position = anchored_position(spec.anchor, monitor, size);
    window.set_position(position)?;
    window.set_size(size)?;
    window.set_position(position)
}

fn anchored_position(
    anchor: Anchor,
    monitor: &Monitor,
    size: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let (origin, area) = match anchor {
        Anchor::Center => (monitor.work_area().position, monitor.work_area().size),
        Anchor::TopCenter => (*monitor.position(), *monitor.size()),
    };
    let x = origin.x + (area.width as i32 - size.width as i32) / 2;
    let y = match anchor {
        Anchor::Center => origin.y + (area.height as i32 - size.height as i32) / 2,
        Anchor::TopCenter => origin.y,
    };
    PhysicalPosition::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_exclude_from_capture_affinity_counts_as_protected() {
        assert!(is_excluded_from_capture(0x11));
        assert!(!is_excluded_from_capture(0x00)); // WDA_NONE : visible dans la vidéo
        assert!(!is_excluded_from_capture(0x01)); // WDA_MONITOR : seulement noircie
    }
}
