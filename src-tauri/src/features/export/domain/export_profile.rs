// Les profils d'export fournis : des valeurs fixes, jamais saisies. Un profil donne son identifiant
// (le seul mot que la page envoie), les textes montrés au créateur et ses réglages `ffmpeg`.

/// La définition à ne pas dépasser, par grand et petit côté : un écran en portrait inverse les bornes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameLimit {
    pub long_side: u32,
    pub short_side: u32,
}

const HD_720: FrameLimit = FrameLimit {
    long_side: 1280,
    short_side: 720,
};
const HD_1080: FrameLimit = FrameLimit {
    long_side: 1920,
    short_side: 1080,
};

/// Le son de la vidéo est déjà en AAC : le recopier évite une seconde perte.
const COPY_SOUND: &[&str] = &["-c:a", "copy"];

/// Un profil d'export : ses textes et ses réglages, un argument `ffmpeg` par élément.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportProfile {
    pub id: &'static str,
    /// Le nom affiché, repris dans le nom du fichier exporté.
    pub label: &'static str,
    pub usage: &'static str,
    /// Ce que le profil change à la vidéo, en mots simples.
    pub effect: &'static str,
    /// `None` : la définition de la vidéo est gardée.
    pub frame_limit: Option<FrameLimit>,
    pub video_arguments: &'static [&'static str],
    pub audio_arguments: &'static [&'static str],
}

impl ExportProfile {
    /// Les réglages d'envoi conseillés par YouTube : définition gardée, 30 images par seconde, une
    /// image clé toutes les demi-secondes, son AAC à 384 kbit/s.
    pub const YOUTUBE: Self = Self {
        id: "youtube",
        label: "YouTube",
        usage: "Pour publier sur YouTube",
        effect: "Réglages conseillés par YouTube : même définition, 30 images par seconde.",
        frame_limit: None,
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

    pub const LIGHT: Self = Self {
        id: "light",
        label: "Léger",
        usage: "Pour envoyer ou stocker un fichier plus petit",
        effect: "Même définition et même fluidité, fichier plus léger.",
        frame_limit: None,
        video_arguments: &[
            "-c:v", "libx264", "-preset", "slow", "-crf", "28", "-pix_fmt", "yuv420p",
        ],
        audio_arguments: COPY_SOUND,
    };

    pub const ARCHIVE: Self = Self {
        id: "archive",
        label: "Archive",
        usage: "Pour garder une copie de qualité",
        effect: "Image identique à l'œil, même définition. Le fichier peut peser plus lourd.",
        frame_limit: None,
        video_arguments: &[
            "-c:v", "libx264", "-preset", "slow", "-crf", "16", "-pix_fmt", "yuv420p",
        ],
        audio_arguments: COPY_SOUND,
    };

    pub const COURSE: Self = Self {
        id: "course",
        label: "Formation en ligne",
        usage: "Pour une plateforme de cours",
        effect: "Image réduite à 720p au plus, fichier léger, lisible par la plupart des lecteurs.",
        frame_limit: Some(HD_720),
        video_arguments: &["-c:v", "libx264", "-crf", "24", "-pix_fmt", "yuv420p"],
        audio_arguments: COPY_SOUND,
    };

    pub const SOCIAL: Self = Self {
        id: "social",
        label: "Réseaux sociaux",
        usage: "Pour LinkedIn et X",
        effect: "Image en 1080p au plus. X limite la durée des vidéos.",
        frame_limit: Some(HD_1080),
        video_arguments: &[
            "-c:v", "libx264", "-crf", "21", "-maxrate", "8M", "-bufsize", "16M", "-pix_fmt",
            "yuv420p",
        ],
        audio_arguments: COPY_SOUND,
    };

    /// Tous les profils fournis, dans l'ordre de la liste montrée au créateur.
    pub const ALL: &'static [Self] = &[
        Self::YOUTUBE,
        Self::LIGHT,
        Self::ARCHIVE,
        Self::COURSE,
        Self::SOCIAL,
    ];

    /// Le profil de cet identifiant ; `None` pour tout mot inconnu.
    pub fn by_id(id: &str) -> Option<Self> {
        Self::ALL.iter().find(|profile| profile.id == id).copied()
    }

    /// Le dernier profil utilisé, présélectionné : « YouTube » la première fois ou pour un mot inconnu.
    pub fn preselected(last_used: Option<&str>) -> Self {
        last_used.and_then(Self::by_id).unwrap_or(Self::YOUTUBE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_identifiers_give_a_profile() {
        for profile in ExportProfile::ALL {
            assert_eq!(ExportProfile::by_id(profile.id), Some(*profile));
        }
        for unknown in ["", "YouTube", "youtube ", "../youtube"] {
            assert_eq!(ExportProfile::by_id(unknown), None, "{unknown}");
        }
        assert_eq!(ExportProfile::preselected(None), ExportProfile::YOUTUBE);
        assert_eq!(
            ExportProfile::preselected(Some("x")),
            ExportProfile::YOUTUBE
        );
        assert_eq!(
            ExportProfile::preselected(Some("archive")),
            ExportProfile::ARCHIVE
        );
    }
}
