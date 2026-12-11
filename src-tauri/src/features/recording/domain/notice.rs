// Les messages que Wouzz adresse au créateur par une notification Windows. Ils ne montrent que
// le dossier `Vidéos\Wouzz` et le nom du micro choisi, jamais un chemin du système ni une erreur brute (S11).

use std::borrow::Cow;

use super::start_failure::StartFailure;
use crate::features::input::domain::shortcut::ShortcutAction;

/// Ce que Wouzz a à dire par notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// L'espace libre est déjà insuffisant : l'enregistrement n'a pas démarré.
    DiskFullAtStart,
    /// Le disque s'est rempli en cours de route : l'enregistrement s'est arrêté, la vidéo est gardée.
    DiskFullStopped,
    /// Le raccourci de cette action (`shortcut`, par exemple « Ctrl + Maj + R ») est déjà pris par une
    /// autre application.
    ShortcutTaken {
        action: ShortcutAction,
        shortcut: String,
    },
    /// La capture s'est arrêtée seule (écran débranché, écriture refusée) : la vidéo est gardée.
    CaptureStopped,
    /// Le micro a disparu (débranché) : l'image continue, la suite de la vidéo est sans voix.
    MicrophoneLost,
    /// La voix n'a pas pu démarrer (micro absent ou refusé, encodeur) : la vidéo part sans voix.
    VoiceUnavailable,
    /// Aucune sortie son exploitable : la vidéo part sans le son du PC (la voix, elle, est gardée).
    SystemSoundUnavailable,
    /// Windows refuse le zoom (grossissement de l'écran) : il ne s'allume pas.
    ZoomUnavailable,
    /// Le micro choisi dans le panneau est introuvable (débranché, identifiant changé) : la voix est
    /// enregistrée avec le micro par défaut de Windows. `name` est le nom que le créateur avait choisi.
    ChosenMicrophoneMissing { name: String },
    /// Le dossier des vidéos choisi dans les Réglages est introuvable (clé USB retirée) : la vidéo est
    /// enregistrée dans `Vidéos\Wouzz`.
    ChosenFolderMissing,
    /// La caméra choisie pour la bulle est introuvable (débranchée) ou ne s'ouvre pas (occupée) : la bulle utilise la caméra par
    /// défaut. `name` est le nom que le créateur avait choisi.
    ChosenCameraMissing { name: String },
    /// Le fichier des réglages était illisible ou hors bornes : Wouzz a repris ceux du « Tutoriel ».
    SettingsDamaged,
    /// Une entrée du fichier des préréglages était illisible : elle est écartée, les autres sont gardées.
    PresetsDiscarded,
    /// L'enregistrement n'a pas démarré (hors disque plein) : la cause, en mots simples.
    StartFailed(StartFailure),
    /// Le prompteur ne s'est pas ouvert : Wouzz n'a pas pu le protéger de la capture, donc il reste fermé.
    PrompterUnavailable,
}

impl Notice {
    pub fn title(&self) -> &'static str {
        match self {
            Self::DiskFullAtStart | Self::DiskFullStopped => "Disque plein",
            Self::ShortcutTaken { .. } => "Raccourci indisponible",
            Self::CaptureStopped => "Enregistrement arrêté",
            Self::MicrophoneLost => "Micro débranché",
            Self::VoiceUnavailable => "Enregistrement sans voix",
            Self::SystemSoundUnavailable => "Son du PC indisponible",
            Self::ZoomUnavailable => "Zoom indisponible",
            Self::ChosenMicrophoneMissing { .. } => "Micro introuvable",
            Self::ChosenFolderMissing => "Dossier introuvable",
            Self::ChosenCameraMissing { .. } => "Caméra indisponible",
            Self::SettingsDamaged => "Réglages réinitialisés",
            Self::PresetsDiscarded => "Préréglages écartés",
            Self::StartFailed(_) => "L'enregistrement n'a pas pu démarrer",
            Self::PrompterUnavailable => "Prompteur indisponible",
        }
    }

    pub fn body(&self) -> Cow<'static, str> {
        let text = match self {
            Self::ChosenMicrophoneMissing { name } => {
                return Cow::Owned(format!(
                    "« {name} » est introuvable : la voix est enregistrée avec le micro par défaut de Windows."
                ));
            }
            Self::ChosenCameraMissing { name } => {
                return Cow::Owned(format!(
                    "« {name} » est indisponible : la bulle utilise la caméra par défaut de Windows."
                ));
            }
            Self::StartFailed(cause) => cause.explanation(),
            Self::ShortcutTaken { action, shortcut } => {
                return Cow::Owned(format!(
                    "{shortcut} est déjà pris par une autre application. {}",
                    taken_consequence(*action)
                ));
            }
            Self::ChosenFolderMissing => {
                "Le dossier des vidéos choisi est introuvable. Cette vidéo est enregistrée dans Vidéos\\Wouzz."
            }
            Self::DiskFullAtStart => {
                "L'enregistrement n'a pas démarré : il reste trop peu de place sur le disque. Libérez de l'espace, puis réessayez. Vos vidéos se trouvent dans Vidéos\\Wouzz."
            }
            Self::DiskFullStopped => {
                "L'enregistrement s'est arrêté : le disque est plein. Votre vidéo a été gardée dans Vidéos\\Wouzz."
            }
            Self::CaptureStopped => {
                "L'enregistrement s'est arrêté : l'écran n'est plus disponible. Votre vidéo a été gardée dans Vidéos\\Wouzz."
            }
            Self::MicrophoneLost => {
                "Le micro n'est plus disponible. L'enregistrement continue, mais la suite de la vidéo n'aura pas de voix."
            }
            Self::VoiceUnavailable => {
                "La voix ne peut pas être enregistrée. L'enregistrement continue, sans voix."
            }
            Self::SystemSoundUnavailable => {
                "Le son du PC n'a pas pu être capté : aucune sortie son n'est disponible. L'enregistrement continue, sans le son du PC."
            }
            Self::SettingsDamaged => {
                "Vos réglages étaient illisibles : Wouzz a repris ceux du préréglage Tutoriel."
            }
            Self::PresetsDiscarded => {
                "Un ou plusieurs de vos préréglages étaient illisibles : Wouzz les a écartés et garde les autres."
            }
            Self::ZoomUnavailable => {
                "Windows ne permet pas de grossir l'écran pour le moment. Le zoom ne s'est pas allumé ; le reste de Wouzz continue."
            }
            Self::PrompterUnavailable => "Le prompteur ne s'est pas ouvert. Réessayez.",
        };
        Cow::Borrowed(text)
    }
}

/// Ce que le créateur ne peut plus faire au clavier, ou comment faire autrement.
fn taken_consequence(action: ShortcutAction) -> &'static str {
    match action {
        ShortcutAction::Record => "Utilisez le menu de l'icône de Wouzz pour enregistrer.",
        ShortcutAction::Spotlight => "Vous ne pourrez pas allumer le projecteur au clavier.",
        ShortcutAction::Annotate => "Vous ne pourrez pas dessiner à l'écran au clavier.",
        ShortcutAction::Zoom => "Vous ne pourrez pas zoomer au clavier.",
        ShortcutAction::BubbleFullscreen => {
            "Vous ne pourrez pas mettre la webcam en plein écran au clavier."
        }
        ShortcutAction::BubbleToggle => {
            "Vous ne pourrez pas allumer ou éteindre la bulle caméra au clavier."
        }
        ShortcutAction::PrompterPlayPause => {
            "Vous ne pourrez pas lire ou mettre en pause le prompteur au clavier."
        }
        ShortcutAction::PrompterRestart => {
            "Vous ne pourrez pas revenir au début du prompteur au clavier."
        }
        ShortcutAction::BubbleTopLeft
        | ShortcutAction::BubbleTopRight
        | ShortcutAction::BubbleBottomLeft
        | ShortcutAction::BubbleBottomRight => {
            "Vous ne pourrez pas placer la bulle caméra dans ce coin au clavier."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Notice> {
        let taken = ShortcutAction::ALL.map(|action| Notice::ShortcutTaken {
            action,
            shortcut: action.origin().label(),
        });
        let mut notices = vec![
            Notice::DiskFullAtStart,
            Notice::DiskFullStopped,
            Notice::CaptureStopped,
            Notice::MicrophoneLost,
            Notice::VoiceUnavailable,
            Notice::SystemSoundUnavailable,
            Notice::ZoomUnavailable,
            Notice::SettingsDamaged,
            Notice::PresetsDiscarded,
            Notice::ChosenFolderMissing,
            Notice::PrompterUnavailable,
            Notice::ChosenCameraMissing {
                name: "Caméra USB Lumo".to_string(),
            },
            missing_microphone("Rode NT-USB"),
        ];
        notices.extend(taken);
        notices.extend([
            Notice::StartFailed(StartFailure::Folder),
            Notice::StartFailed(StartFailure::Screen),
            Notice::StartFailed(StartFailure::Capture),
        ]);
        notices
    }

    #[test]
    fn taken_shortcut_names_the_shortcut_in_use() {
        let notice = Notice::ShortcutTaken {
            action: ShortcutAction::Zoom,
            shortcut: "Ctrl + Alt + Z".to_string(),
        };
        assert_eq!(
            notice.body(),
            "Ctrl + Alt + Z est déjà pris par une autre application. Vous ne pourrez pas zoomer au clavier."
        );
    }

    fn missing_microphone(name: &str) -> Notice {
        Notice::ChosenMicrophoneMissing {
            name: name.to_string(),
        }
    }

    #[test]
    fn missing_microphone_names_the_choice_and_the_default_microphone() {
        let notice = missing_microphone("Rode NT-USB");
        assert_eq!(
            notice.body(),
            "« Rode NT-USB » est introuvable : la voix est enregistrée avec le micro par défaut de Windows."
        );
        assert_eq!(notice.title(), "Micro introuvable");
    }

    #[test]
    fn missing_folder_says_the_video_went_to_the_default_folder_without_a_path() {
        let body = Notice::ChosenFolderMissing.body();
        assert!(body.contains("Vidéos\\Wouzz"));
        assert!(!body.contains(":\\"));
    }

    #[test]
    fn missing_camera_names_the_choice_and_the_default_camera() {
        let notice = Notice::ChosenCameraMissing {
            name: "Caméra USB Lumo".to_string(),
        };
        assert_eq!(
            notice.body(),
            "« Caméra USB Lumo » est indisponible : la bulle utilise la caméra par défaut de Windows."
        );
        assert_eq!(notice.title(), "Caméra indisponible");
    }

    #[test]
    fn start_failure_has_its_own_title_and_the_cause() {
        let notice = Notice::StartFailed(StartFailure::Screen);
        assert_eq!(notice.title(), "L'enregistrement n'a pas pu démarrer");
        assert!(notice.body().contains("écran"));
    }

    #[test]
    fn voice_unavailable_says_the_recording_goes_on_without_voice() {
        let body = Notice::VoiceUnavailable.body();
        assert!(body.contains("L'enregistrement continue, sans voix"));
        assert_eq!(Notice::VoiceUnavailable.title(), "Enregistrement sans voix");
    }

    #[test]
    fn system_sound_unavailable_says_the_recording_goes_on_without_it() {
        let body = Notice::SystemSoundUnavailable.body();
        assert!(body.contains("n'a pas pu être capté"));
        assert!(body.contains("L'enregistrement continue"));
    }

    #[test]
    fn damaged_settings_say_the_tutorial_values_were_taken() {
        let body = Notice::SettingsDamaged.body();
        assert!(body.contains("illisibles") && body.contains("Tutoriel"));
    }

    #[test]
    fn messages_never_show_a_system_path() {
        for notice in all() {
            let text = format!("{} {}", notice.title(), notice.body());
            assert!(!text.contains(":\\"), "{notice:?}");
            assert!(!text.contains("AppData"), "{notice:?}");
        }
    }

    #[test]
    fn microphone_lost_says_the_recording_goes_on_without_naming_the_device() {
        let body = Notice::MicrophoneLost.body();
        assert!(body.contains("L'enregistrement continue"));
        assert!(!body.to_lowercase().contains("usb"));
    }

    #[test]
    fn kept_video_messages_name_the_wouzz_folder() {
        assert!(Notice::DiskFullAtStart.body().contains("Vidéos\\Wouzz"));
        assert!(Notice::DiskFullStopped.body().contains("Vidéos\\Wouzz"));
        assert!(Notice::CaptureStopped.body().contains("Vidéos\\Wouzz"));
    }
}
