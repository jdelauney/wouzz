// La découpe de la fenêtre de la bulle caméra selon sa forme (disque, carré, rectangle ou portrait aux
// angles arrondis) : région Win32 posée par `SetWindowRgn`. Avec l'ombre, la fenêtre a une marge autour de la bulle
// et la région la suit : la forme de la bulle élargie de cette marge.

use tauri::WebviewWindow;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    CreateEllipticRgn, CreateRoundRectRgn, DeleteObject, HGDIOBJ, HRGN, SetWindowRgn,
};

use crate::features::camera::domain::bubble_shape::BubbleShape;

/// Ce qui décide de la découpe : la forme, la marge d'ombre autour de la bulle (pixels physiques) et
/// l'arrondi des coins en %. Venu des Réglages par l'appelant : cette couche ne les lit pas elle-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Outline {
    pub(super) shape: BubbleShape,
    pub(super) margin: i32,
    pub(super) corner_percent: u16,
}

/// Découpe la fenêtre de `size` = (largeur, hauteur), marge d'ombre comprise, selon `outline`
/// (`SetWindowRgn`), comme le projecteur : tout ce qui est hors de la forme laisse passer la souris et ne
/// s'affiche pas.
pub(super) fn make_shape(
    window: &WebviewWindow,
    size: (i32, i32),
    outline: Outline,
) -> Result<(), String> {
    let handle = window
        .hwnd()
        .map_err(|error| format!("poignée de la bulle caméra : {error}"))?;
    let hwnd = HWND(handle.0);
    // SAFETY : région créée ici ; en cas de succès Windows en devient propriétaire, sinon on la libère.
    unsafe {
        let region = create_region(size, outline);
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
unsafe fn create_region((width, height): (i32, i32), outline: Outline) -> HRGN {
    let Outline {
        shape,
        margin,
        corner_percent,
    } = outline;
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
