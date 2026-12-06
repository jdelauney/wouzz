// Calque d'effets Windows : une petite fenêtre Win32 transparente, toujours au-dessus, qui laisse
// passer clics et saisie, dessinée en Direct2D et déplacée sur le curseur à chaque image.
// Hors WebView, pour rester fluide et laisser passer les clics de façon fiable.
// Le calque n'est volontairement PAS exclu de la capture : il doit apparaître dans les vidéos.

use std::ptr::null_mut;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Foundation::Numerics::Vector2;
use windows::Win32::Foundation::{
    COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1CreateFactory, ID2D1Factory, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, MONITOR_DEFAULTTONEAREST, MonitorFromPoint, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetCursorInfo, GetCursorPos, HWND_TOPMOST, MSG, PM_REMOVE, PeekMessageW, RegisterClassExW,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow,
    TranslateMessage, ULW_ALPHA, UnregisterClassW, UpdateLayeredWindow, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use crate::features::overlay::EffectsState;
use crate::features::overlay::domain::ring::{Bounds, Color, Ring};

const WINDOW_CLASS_NAME: PCWSTR = w!("WouzzOverlayWindow");
/// Attente quand le compositeur de Windows ne donne pas le rythme (DwmFlush en échec).
const FALLBACK_FRAME_DELAY: Duration = Duration::from_millis(16);
/// Pause entre deux vérifications quand les effets sont coupés.
const HIDDEN_POLL_DELAY: Duration = Duration::from_millis(50);
/// Délai entre deux remises du calque au premier plan.
const RAISE_INTERVAL: Duration = Duration::from_millis(100);
/// Résolution d'un écran à 100 % d'échelle.
const STANDARD_DPI: u32 = 96;
const FULLY_OPAQUE: u8 = 255;
const TRANSPARENT: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};
/// Résolution de référence de Direct2D : une unité dessinée = un pixel.
const ONE_UNIT_PER_PIXEL_DPI: f32 = 96.0;

/// Calque d'effets en marche. Son fil s'arrête et se referme quand l'objet est détruit.
pub struct OverlayWindow {
    stop_requested: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl OverlayWindow {
    /// Démarre le calque dans son propre fil : la boucle de messages d'une fenêtre Win32
    /// appartient au fil qui l'a créée.
    pub fn start(ring: Ring, effects: EffectsState) -> Self {
        let stop_requested = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop_requested);
        let thread = thread::spawn(move || {
            if let Err(error) = run(&ring, &effects, &thread_stop) {
                eprintln!("calque d'effets arrêté : {error}");
            }
        });
        Self {
            stop_requested,
            thread: Some(thread),
        }
    }
}

impl Drop for OverlayWindow {
    fn drop(&mut self) {
        self.stop_requested.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(ring: &Ring, effects: &EffectsState, stop_requested: &AtomicBool) -> Result<()> {
    // Le calque doit connaître les pixels réels de chaque écran, quelle que soit son échelle.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let window = LayeredWindow::create(ring.canvas_size())?;
    let mut rendering = ScaledRing::render(ring, STANDARD_DPI)?;
    let mut is_shown = false;
    let mut last_raise = Instant::now();

    while !stop_requested.load(Ordering::Relaxed) {
        pump_messages();
        if effects.is_active() {
            follow_cursor(
                &window,
                ring,
                &mut rendering,
                &mut is_shown,
                &mut last_raise,
            );
            wait_for_next_frame();
        } else {
            hide(&window, &mut is_shown);
            thread::sleep(HIDDEN_POLL_DELAY);
        }
    }
    Ok(())
}

/// Place l'anneau sur le curseur, et l'affiche s'il ne l'était pas encore.
/// Masqué tant que Windows masque le curseur ; repasse au premier plan à intervalle régulier.
fn follow_cursor(
    window: &LayeredWindow,
    ring: &Ring,
    rendering: &mut ScaledRing,
    is_shown: &mut bool,
    last_raise: &mut Instant,
) {
    let mut cursor = POINT::default();
    // Échec possible sur un bureau verrouillé : l'image est sautée, la suivante réessaie.
    if unsafe { GetCursorPos(&mut cursor) }.is_err() {
        return;
    }
    if !is_cursor_visible() {
        hide(window, is_shown);
        return;
    }
    // L'échelle de l'écran sous le curseur : le trait se redessine quand elle change.
    let dpi = monitor_dpi(cursor);
    if dpi != rendering.dpi {
        // Échec de dessin : on garde l'ancienne image, la suivante réessaie.
        if let Ok(new_rendering) = ScaledRing::render(ring, dpi) {
            *rendering = new_rendering;
        }
    }
    let bounds = rendering.ring.bounds_around(cursor.x, cursor.y);
    if window.present(&rendering.bitmap, bounds).is_err() {
        return;
    }
    if !*is_shown {
        window.show();
        *is_shown = true;
    }
    if last_raise.elapsed() >= RAISE_INTERVAL {
        window.raise();
        *last_raise = Instant::now();
    }
}

/// Windows masque le curseur (vidéo plein écran, saisie) : l'anneau le suit.
/// En cas d'échec de lecture, on le considère visible plutôt que de faire disparaître l'anneau.
fn is_cursor_visible() -> bool {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    match unsafe { GetCursorInfo(&mut info) } {
        Ok(()) => info.flags.0 & CURSOR_SHOWING.0 != 0,
        Err(_) => true,
    }
}

/// Résolution (en ppp) de l'écran qui contient le point ; 96 si Windows ne la donne pas.
fn monitor_dpi(point: POINT) -> u32 {
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let (mut dpi_x, mut dpi_y) = (0, 0);
    match unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) } {
        Ok(()) if dpi_x > 0 => dpi_x,
        _ => STANDARD_DPI,
    }
}

fn hide(window: &LayeredWindow, is_shown: &mut bool) {
    if *is_shown {
        window.hide();
        *is_shown = false;
    }
}

fn pump_messages() {
    let mut message = MSG::default();
    while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// Cale le dessin sur le rafraîchissement de l'écran : une position lue par image affichée.
fn wait_for_next_frame() {
    if unsafe { DwmFlush() }.is_err() {
        thread::sleep(FALLBACK_FRAME_DELAY);
    }
}

/// Le calque n'a aucun message à traiter lui-même : Windows s'en charge par défaut.
extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Fenêtre du calque : transparente aux clics, jamais active, absente de la barre des tâches.
struct LayeredWindow {
    handle: HWND,
    instance: HINSTANCE,
}

impl LayeredWindow {
    fn create(size: i32) -> Result<Self> {
        unsafe {
            let instance: HINSTANCE = GetModuleHandleW(None)?.into();
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(window_procedure),
                hInstance: instance,
                lpszClassName: WINDOW_CLASS_NAME,
                ..Default::default()
            };
            if RegisterClassExW(&class) == 0 {
                return Err(Error::from_thread());
            }
            let handle = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                WINDOW_CLASS_NAME,
                w!("Wouzz – calque d'effets"),
                WS_POPUP,
                0,
                0,
                size,
                size,
                None,
                None,
                Some(instance),
                None,
            );
            match handle {
                Ok(handle) => Ok(Self { handle, instance }),
                Err(error) => {
                    let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(instance));
                    Err(error)
                }
            }
        }
    }

    /// Pose l'image de l'anneau (transparence par pixel) à la position voulue.
    fn present(&self, bitmap: &RingBitmap, bounds: Bounds) -> Result<()> {
        let position = POINT {
            x: bounds.left,
            y: bounds.top,
        };
        let size = SIZE {
            cx: bounds.size,
            cy: bounds.size,
        };
        let source_origin = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: FULLY_OPAQUE,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(
                self.handle,
                None,
                Some(&position),
                Some(&size),
                Some(bitmap.device_context),
                Some(&source_origin),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }

    /// Affiche sans activer : le calque ne prend jamais le focus.
    fn show(&self) {
        let _ = unsafe { ShowWindow(self.handle, SW_SHOWNOACTIVATE) };
    }

    fn hide(&self) {
        let _ = unsafe { ShowWindow(self.handle, SW_HIDE) };
    }

    /// Remet le calque au premier plan sans l'activer : le menu Démarrer ou la barre des
    /// tâches l'ont peut-être recouvert.
    fn raise(&self) {
        let _ = unsafe {
            SetWindowPos(
                self.handle,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
    }
}

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.handle);
            let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(self.instance));
        }
    }
}

/// Anneau et son image, pour l'échelle d'un écran donné.
struct ScaledRing {
    dpi: u32,
    ring: Ring,
    bitmap: RingBitmap,
}

impl ScaledRing {
    fn render(base: &Ring, dpi: u32) -> Result<Self> {
        let ring = base.scaled(dpi as f32 / STANDARD_DPI as f32);
        let bitmap = RingBitmap::render(&ring)?;
        Ok(Self { dpi, ring, bitmap })
    }
}

/// Image de l'anneau en mémoire (pixels BGRA à alpha prémultiplié), dessinée une seule fois :
/// l'anneau ne change pas d'une image à l'autre, seule sa position change.
struct RingBitmap {
    device_context: HDC,
    bitmap: HBITMAP,
    previous_object: HGDIOBJ,
}

impl RingBitmap {
    fn render(ring: &Ring) -> Result<Self> {
        let size = ring.canvas_size();
        unsafe {
            let device_context = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size,
                    // Hauteur négative : lignes du haut vers le bas, comme Direct2D.
                    biHeight: -size,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = null_mut();
            let bitmap = match CreateDIBSection(
                Some(device_context),
                &info,
                DIB_RGB_COLORS,
                &mut pixels,
                None,
                0,
            ) {
                Ok(bitmap) => bitmap,
                Err(error) => {
                    let _ = DeleteDC(device_context);
                    return Err(error);
                }
            };
            let previous_object = SelectObject(device_context, bitmap.into());
            // Construit avant le dessin : si celui-ci échoue, `Drop` libère tout.
            let rendered = Self {
                device_context,
                bitmap,
                previous_object,
            };
            draw_ring(device_context, ring)?;
            Ok(rendered)
        }
    }
}

impl Drop for RingBitmap {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.device_context, self.previous_object);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.device_context);
        }
    }
}

/// Dessine le liseré sombre puis le trait violet par-dessus, dans le contexte donné.
unsafe fn draw_ring(device_context: HDC, ring: &Ring) -> Result<()> {
    let size = ring.canvas_size();
    let factory: ID2D1Factory =
        unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
    let properties = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: ONE_UNIT_PER_PIXEL_DPI,
        dpiY: ONE_UNIT_PER_PIXEL_DPI,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    };
    let area = RECT {
        left: 0,
        top: 0,
        right: size,
        bottom: size,
    };
    unsafe {
        let target = factory.CreateDCRenderTarget(&properties)?;
        target.BindDC(device_context, &area)?;
        let outline_brush =
            target.CreateSolidColorBrush(&to_d2d_color(ring.outline_color), None)?;
        let ring_brush = target.CreateSolidColorBrush(&to_d2d_color(ring.color), None)?;

        let center = size as f32 / 2.0;
        let ellipse = D2D1_ELLIPSE {
            point: Vector2 {
                x: center,
                y: center,
            },
            radiusX: ring.radius,
            radiusY: ring.radius,
        };
        let outline_stroke = ring.thickness + 2.0 * ring.outline_width;

        target.BeginDraw();
        target.Clear(Some(&TRANSPARENT));
        target.DrawEllipse(
            &ellipse,
            &outline_brush,
            outline_stroke,
            None::<&ID2D1StrokeStyle>,
        );
        target.DrawEllipse(
            &ellipse,
            &ring_brush,
            ring.thickness,
            None::<&ID2D1StrokeStyle>,
        );
        target.EndDraw(None, None)
    }
}

fn to_d2d_color(color: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: f32::from(color.red) / 255.0,
        g: f32::from(color.green) / 255.0,
        b: f32::from(color.blue) / 255.0,
        a: 1.0,
    }
}
