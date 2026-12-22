// Les profils d'export fournis : des valeurs fixes, jamais saisies. Un profil donne son nom (repris
// dans le nom du fichier) et ses réglages `ffmpeg` pour l'image et le son.

/// Un profil d'export : son nom affiché et ses réglages, un argument `ffmpeg` par élément.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportProfile {
    pub label: &'static str,
    pub video_arguments: &'static [&'static str],
    pub audio_arguments: &'static [&'static str],
}

impl ExportProfile {
    /// Les réglages d'envoi conseillés par YouTube : définition gardée, 30 images par seconde, une
    /// image clé toutes les demi-secondes, son AAC à 384 kbit/s.
    pub const YOUTUBE: Self = Self {
        label: "YouTube",
        video_arguments: &[
            "-c:v",
            "libx264",
            "-crf",
            "18",
            "-maxrate",
            "12M",
            "-bufsize",
            "24M",
            "-profile:v",
            "high",
            "-pix_fmt",
            "yuv420p",
            "-r",
            "30",
            "-g",
            "15",
            "-bf",
            "2",
        ],
        audio_arguments: &["-c:a", "aac", "-b:a", "384k", "-ar", "48000"],
    };

    /// Tous les profils fournis (le nettoyage des fichiers de travail les parcourt).
    pub const ALL: &'static [Self] = &[Self::YOUTUBE];
}
