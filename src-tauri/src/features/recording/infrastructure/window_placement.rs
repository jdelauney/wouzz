// Pose d'une fenêtre de contrôle sur l'écran enregistré : protégée de la capture, réglée, puis placée
// en pixels physiques. Appelée par `control_windows` avant que la fenêtre ne soit montrée.

use tauri::{Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use super::capture_protection::capture_protection_enabled;
use super::control_windows::{Anchor, WindowSpec};

/// Protège la fenêtre de la capture, règle son comportement et la pose sur l'écran.
pub(super) fn protect_and_place(
    window: &WebviewWindow,
    spec: &WindowSpec,
    monitor: &Monitor,
) -> Result<(), String> {
    window
        .set_content_protected(capture_protection_enabled())
        .map_err(|error| format!("protection de la capture refusée : {error}"))?;
    if !spec.is_interactive {
        window
            .set_ignore_cursor_events(true)
            .map_err(|error| error.to_string())?;
    }
    place(window, spec, monitor).map_err(|error| error.to_string())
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
