// « Créer une version sous-titrée » sur une vidéo sans `.srt` (US-013, T44) : avant de créer, Wouzz
// propose de générer les sous-titres (fenêtre « captions-prompt »), télécharge le modèle s'il manque
// (fenêtre de US-012), transcrit la piste son de la vidéo, puis laisse la création continuer. Refusé,
// annulé ou raté : rien n'est créé, la fenêtre de fin dit pourquoi (transcription annulée, aucune
// parole détectée, échec). Tout ceci bloque : à lancer hors du fil principal.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::features::captions::CaptionService;
use crate::features::captions::domain::caption_cues::srt_path_of;
use crate::features::captions::infrastructure::captions_prompt_window::CaptionsPromptWindow;
use crate::features::captions::infrastructure::model_window::{CaptionModelWindow, ModelOrigin};
use crate::features::captions::jobs::CaptionStatus;

/// Ce qui permet de s'assurer que la vidéo a ses sous-titres.
pub(super) struct CaptionsFirst {
    pub service: CaptionService,
    pub prompt: CaptionsPromptWindow,
    pub model: CaptionModelWindow,
    /// La vidéo comme elle a été enregistrée : la clé des transcriptions de sa fenêtre de fin.
    pub recorded: PathBuf,
    /// Le son du PC est dans la vidéo : il sera transcrit avec la voix.
    pub has_pc_sound: bool,
}

/// Ce que la création peut faire ensuite.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum CaptionsReady {
    /// Le `.srt` est là : la création continue.
    Yes,
    /// Le créateur a dit non, ou la transcription n'a rien donné : rien n'est créé.
    No,
}

impl CaptionsFirst {
    /// Le `.srt` de `video` existe, ou le créateur le fait générer. `abandon` levé (« Annuler », fenêtre
    /// de fin fermée) : on s'arrête là. `Err` avec le message pour le créateur quand une autre
    /// proposition de sous-titres est déjà ouverte.
    pub fn ensure(&self, video: &Path, abandon: &AtomicBool) -> Result<CaptionsReady, String> {
        if srt_path_of(video).is_file() {
            return Ok(CaptionsReady::Yes);
        }
        if !self.prompt.ask(self.has_pc_sound, abandon)? {
            return Ok(CaptionsReady::No);
        }
        // Le modèle manque : la fenêtre de téléchargement de US-012 s'ouvre (« Annuler » : non), et se
        // ferme si l'on abandonne pendant qu'elle est ouverte.
        if !self.model.ask(ModelOrigin::Version, abandon) || abandon.load(Ordering::Relaxed) {
            return Ok(CaptionsReady::No);
        }
        let status = self.service.generate_from_video(&self.recorded, video);
        Ok(if status == CaptionStatus::Created {
            CaptionsReady::Yes
        } else {
            CaptionsReady::No
        })
    }
}
