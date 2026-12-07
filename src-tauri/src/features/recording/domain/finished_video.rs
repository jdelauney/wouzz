// La vidéo que le créateur vient d'enregistrer, vue depuis la fenêtre de fin : où elle est, combien
// de temps elle dure, et où elle en est (en finalisation, prête, introuvable). Règle pure : aucun
// accès aux fichiers, l'appelant dit si le fichier existe encore.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

/// Où en est la vidéo. « Introuvable » n'est jamais gardé : il se constate à chaque action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum VideoState {
    /// L'encodeur écrit encore la fin du fichier.
    Finalizing,
    /// L'encodeur a fermé le fichier : la vidéo se lit.
    Ready,
    /// Le fichier n'est plus là (déplacé ou supprimé depuis l'arrêt).
    Missing,
}

/// Une vidéo enregistrée : son fichier, la durée mesurée par l'enregistrement, son état.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishedVideo {
    path: PathBuf,
    /// Le fichier tel qu'il a été enregistré : il ne change pas quand la vidéo est renommée, et
    /// relie la vidéo à ses sous-titres en cours de transcription.
    recorded: PathBuf,
    duration: Duration,
    state: VideoState,
}

impl FinishedVideo {
    /// La vidéo qui vient d'être arrêtée : son fichier se finalise encore.
    pub fn finalizing(path: PathBuf, duration: Duration) -> Self {
        Self {
            recorded: path.clone(),
            path,
            duration,
            state: VideoState::Finalizing,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn recorded_path(&self) -> &Path {
        &self.recorded
    }

    pub fn state(&self) -> VideoState {
        self.state
    }

    /// L'encodeur a fermé le fichier.
    pub fn mark_ready(&mut self) {
        self.state = VideoState::Ready;
    }

    /// La vidéo a été renommée : Ouvrir et Afficher dans le dossier suivent le nouveau fichier.
    pub fn move_to(&mut self, path: PathBuf) {
        self.path = path;
    }

    /// Le nom du fichier, extension comprise (`2026-12-06 14-32.mp4`).
    pub fn file_name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Le nom sans l'extension (`2026-12-06 14-32`), tel que le créateur le lit et le nommera.
    pub fn name(&self) -> String {
        self.path
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// La durée, lisible (« 4 min 12 s »).
    pub fn duration_text(&self) -> String {
        format_duration(self.duration)
    }
}

/// « 4 min 12 s » ; « 45 s » sous la minute. Les secondes sont arrondies à la plus proche.
pub fn format_duration(duration: Duration) -> String {
    let total = duration.as_secs_f64().round() as u64;
    let (minutes, seconds) = (total / 60, total % 60);
    if minutes == 0 {
        format!("{seconds} s")
    } else {
        format!("{minutes} min {seconds:02} s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_is_written_in_minutes_and_seconds() {
        assert_eq!(format_duration(Duration::from_secs(252)), "4 min 12 s");
        assert_eq!(format_duration(Duration::from_secs(60)), "1 min 00 s");
        assert_eq!(format_duration(Duration::from_secs(3725)), "62 min 05 s");
    }

    #[test]
    fn duration_under_a_minute_has_only_seconds() {
        assert_eq!(format_duration(Duration::from_millis(44_600)), "45 s");
        assert_eq!(format_duration(Duration::ZERO), "0 s");
    }
}
