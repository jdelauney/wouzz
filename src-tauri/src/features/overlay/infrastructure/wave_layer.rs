// Ondes de clic à l'écran : une petite fenêtre en couches par onde en cours, tirée d'une réserve
// et remise dedans quand l'onde est finie. Une onde reste là où le clic a eu lieu, même si le
// curseur s'éloigne ; seules de petites fenêtres sont redessinées (jamais l'écran entier).

use std::time::Instant;

use super::layered_window::LayeredWindow;
use super::wave_canvas::WaveCanvas;
use crate::features::input::{ClickButton, ClickEvent};
use crate::features::overlay::domain::click_wave::{ClickKind, ClickWave};

/// Ondes simultanées au plus ; au-delà, la plus ancienne est remplacée (jamais atteint à la main :
/// une onde dure moins d'une seconde).
const MAX_WAVES: usize = 8;

struct ActiveWave {
    wave: ClickWave,
    window: LayeredWindow,
    is_shown: bool,
}

#[derive(Default)]
pub struct WaveLayer {
    active: Vec<ActiveWave>,
    idle_windows: Vec<LayeredWindow>,
    canvas: Option<WaveCanvas>,
}

impl WaveLayer {
    /// Démarre l'onde d'un clic reçu (violette à gauche, ambre à droite) sur un écran de `dpi` ppp.
    pub fn spawn_click(&mut self, click: &ClickEvent, dpi: u32) {
        let kind = match click.button {
            ClickButton::Left => ClickKind::Left,
            ClickButton::Right => ClickKind::Right,
        };
        self.spawn(ClickWave::new(kind, click.x, click.y, click.at, dpi));
    }

    /// Démarre une onde. Si la réserve est pleine, la plus ancienne cède sa fenêtre : un clic
    /// n'est jamais perdu. Sans effet si la fenêtre manque.
    pub fn spawn(&mut self, wave: ClickWave) {
        if self.active.len() >= MAX_WAVES {
            self.replace_oldest(wave);
            return;
        }
        let window = match self.idle_windows.pop() {
            Some(window) => window,
            None => match LayeredWindow::create_additional(wave.canvas_size()) {
                Ok(window) => window,
                Err(_) => return,
            },
        };
        self.active.push(ActiveWave {
            wave,
            window,
            is_shown: false,
        });
    }

    fn replace_oldest(&mut self, wave: ClickWave) {
        if let Some(oldest) = self.active.iter_mut().min_by_key(|a| a.wave.started_at()) {
            oldest.wave = wave;
        }
    }

    /// Redessine chaque onde à l'instant `now` ; celles qui sont finies sont masquées et rendues.
    pub fn draw_frame(&mut self, now: Instant) {
        let mut index = 0;
        while index < self.active.len() {
            if self.draw_wave(index, now) {
                index += 1;
            } else {
                let finished = self.active.swap_remove(index);
                finished.window.hide();
                self.idle_windows.push(finished.window);
            }
        }
    }

    /// Remet les ondes au premier plan, avec l'anneau, sans les activer.
    pub fn raise(&self) {
        for active in self.active.iter().filter(|active| active.is_shown) {
            active.window.raise();
        }
    }

    /// Masque toutes les ondes en cours (effets coupés).
    pub fn clear(&mut self) {
        for finished in self.active.drain(..) {
            finished.window.hide();
            self.idle_windows.push(finished.window);
        }
    }

    /// Dessine l'onde `index` ; `false` quand elle est finie.
    fn draw_wave(&mut self, index: usize, now: Instant) -> bool {
        let wave = self.active[index].wave;
        let Some(look) = wave.look_at(now) else {
            return false;
        };
        // Échec de dessin : l'image est sautée, la suivante réessaie.
        self.ensure_canvas(wave.canvas_size());
        let Some(canvas) = self.canvas.as_ref() else {
            return true;
        };
        if canvas.draw(&look).is_err() {
            return true;
        }
        let active = &mut self.active[index];
        let presented = active
            .window
            .present(canvas.device_context(), wave.bounds())
            .is_ok();
        if presented && !active.is_shown {
            active.window.show();
            active.is_shown = true;
        }
        true
    }

    /// Surface de la bonne taille (recréée seulement si l'échelle de l'écran du clic change).
    fn ensure_canvas(&mut self, size: i32) {
        if self
            .canvas
            .as_ref()
            .is_none_or(|canvas| canvas.size() != size)
        {
            self.canvas = WaveCanvas::create(size).ok();
        }
    }
}
