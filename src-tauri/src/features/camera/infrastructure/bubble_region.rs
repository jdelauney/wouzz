// La découpe de la fenêtre de la bulle caméra selon sa forme (disque, carré, rectangle ou portrait aux
// angles arrondis) : région Win32 posée par `SetWindowRgn`. Avec l'ombre, la fenêtre a une marge autour de la bulle
// et la région la suit : la forme de la bulle élargie de cette marge.

use tauri::{Manager, WebviewWindow};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    CreateEllipticRgn, CreateRoundRectRgn, DeleteObject, HGDIOBJ, HRGN, SetWindowRgn,
};

use crate::features::camera::domain::bubble_shape::BubbleShape;
use crate::features::camera::infrastructure::bubble_look::current_look;

/// Découpe la fenêtre de `size` = (largeur, hauteur), marge d'ombre `margin` comprise, selon la forme
/// (`SetWindowRgn`), comme le projecteur : tout ce qui est hors de la forme laisse passer la souris et ne
/// s'affiche pas. L'arrondi des coins est lu dans les Réglages à chaque découpe : toutes les poses de la
/// fenêtre (placement, zoom, échelle d'écran) suivent ainsi le réglage sans le porter une par une.
pub(super) fn make_shape(
    window: &WebviewWindow,
    size: (i32, i32),
    margin: i32,
    shape: BubbleShape,
) -> Result<(), String> {
    let handle = window
        .hwnd()
        .map_err(|error| format!("poignée de la bulle caméra : {error}"))?;
    let hwnd = HWND(handle.0);
    let corner_percent = current_look(window.app_handle()).corner_percent;
    // SAFETY : région créée ici ; en cas de succès Windows en devient propriétaire, sinon on la libère.
    unsafe {
        let region = create_region(size, margin, (shape, corner_percent));
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(HGDIOBJ(region.0));
            return Err("découpe de la bulle caméra refusée par Windows".to_string());
        }
    }
    Ok(())
}

/// Retire la découpe : la fenêtre redevient un rectangle plein, sans coins arrondis (plein écran).
pub(super) fn clear_shape(window: &WebviewWindow) -> Result<(), String> {
    let handle = window
        .hwnd()
        .map_err(|error| format!("poignée de la bulle caméra : {error}"))?;
    // SAFETY : une région absente (`None`) est permise par `SetWindowRgn` ; aucune région n'est à libérer.
    let done = unsafe { SetWindowRgn(HWND(handle.0), None, true) };
    if done == 0 {
        return Err("découpe de la bulle caméra non retirée par Windows".to_string());
    }
    Ok(())
}

/// SAFETY : appel Win32 sans pointeur ; la région rendue est à confier à `SetWindowRgn` ou à libérer.
unsafe fn create_region(
    (width, height): (i32, i32),
    margin: i32,
    (shape, corner_percent): (BubbleShape, u16),
) -> HRGN {
    // Les angles de la bulle (sans les marges), élargis de la marge de chaque côté.
    let corner =
        shape.corner_diameter(width - 2 * margin, height - 2 * margin, corner_percent) + 2 * margin;
    // SAFETY : voir la règle de la fonction.
    unsafe {
        match shape {
            BubbleShape::Round => CreateEllipticRgn(0, 0, width, height),
            BubbleShape::RoundedSquare | BubbleShape::Rectangle | BubbleShape::Portrait(_) => {
                CreateRoundRectRgn(0, 0, width, height, corner, corner)
            }
        }
    }
}
