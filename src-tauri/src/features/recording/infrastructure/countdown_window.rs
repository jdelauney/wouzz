// Le compte à rebours « 3, 2, 1 » du démarrage (fenêtre « countdown ») et de la reprise (fenêtre
// « resume-countdown »). Fichier frère de `control_windows` : la fenêtre est créée, protégée de la
// capture et posée par `open_hidden`, puis montrée une fois son contenu chargé (`show_when_ready`).

use std::borrow::Cow;
use std::thread;
use std::time::Duration;

use tauri::Monitor;

use super::control_windows::{Anchor, ControlWindows, WindowSpec, log_failure};

/// Étiquette de la fenêtre du compte à rebours du départ : la page (`src/main.tsx`) la reconnaît.
pub(super) const COUNTDOWN_LABEL: &str = "countdown";
/// Étiquette de la fenêtre du compte à rebours de la reprise : la page et la capability la reconnaissent.
pub(super) const RESUME_COUNTDOWN_LABEL: &str = "resume-countdown";
const COUNTDOWN_DURATION: Duration = Duration::from_secs(3);

// Compte à rebours de 128 px ; la fenêtre fait 224 px, le reste est de la marge.
pub(super) const COUNTDOWN_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(COUNTDOWN_LABEL),
    width: 224.0,
    height: 224.0,
    anchor: Anchor::Center,
    is_interactive: false,
};

/// Même fenêtre que le départ, sous sa propre étiquette : un destroy ne touche pas l'autre.
pub(super) const RESUME_COUNTDOWN_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(RESUME_COUNTDOWN_LABEL),
    width: 224.0,
    height: 224.0,
    anchor: Anchor::Center,
    is_interactive: false,
};

impl ControlWindows {
    /// Le « 3, 2, 1 » du démarrage et de la reprise : la fenêtre donnée, pendant la même durée.
    /// `still_wanted` est relu une fois la fenêtre montrée : une prise arrêtée pendant le chargement
    /// ne montre rien.
    pub(super) fn count_down(
        &self,
        monitor: &Monitor,
        spec: &WindowSpec,
        still_wanted: impl Fn() -> bool,
    ) {
        match self.show_countdown(monitor, spec) {
            Ok(()) if still_wanted() => thread::sleep(COUNTDOWN_DURATION),
            // Arrêtée pendant le chargement : la fenêtre est refermée tout de suite.
            Ok(()) => {}
            // Sans compte à rebours visible, on ne fait pas attendre le créateur pour rien.
            Err(reason) => log_failure(&reason),
        }
        self.destroy(&spec.label);
    }

    fn show_countdown(&self, monitor: &Monitor, spec: &WindowSpec) -> Result<(), String> {
        let window = self.open_hidden(spec, monitor)?;
        self.show_when_ready(&window, &spec.label)
    }
}
