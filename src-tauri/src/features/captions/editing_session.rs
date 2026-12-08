// L'éditeur des sous-titres en cours (US-033) : une seule correction à la fois, pour la vidéo d'une
// fenêtre de fin. Le cœur garde ici la vidéo et les phrases lues dans le `.srt` ; la page n'envoie
// jamais de chemin, seulement les textes (elle est un confort, le cœur revérifie tout). Rien ici ne
// dépend de Tauri : la fenêtre est dans `infrastructure/captions_editor_window.rs`.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use super::domain::caption_edit::{
    EditError, EditedCaptions, PhraseProblem, ReplaceError, Replacement, replace_everywhere,
};
use super::infrastructure::srt_file::SrtFile;

/// Ce que donne la lecture de la transcription de départ d'une vidéo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OriginLoad {
    Kept(EditedCaptions),
    /// Aucune n'est gardée : la vidéo n'a jamais été enregistrée par l'éditeur.
    Absent,
    /// Elle est gardée mais ne se lit pas.
    Unreadable,
}

/// Port : où est gardée la transcription de départ (adaptateur fichier : `caption_origin_store.rs`).
pub trait CaptionOriginStore: Send + Sync {
    /// Garde ces phrases comme transcription de départ de la vidéo, sauf si une l'est déjà.
    fn keep_once(&self, video: &Path, captions: &EditedCaptions) -> io::Result<()>;

    /// Ce qui est gardé pour la vidéo, s'il vaut pour les phrases `opened` (lues à l'ouverture) ; sinon absent.
    fn load(&self, video: &Path, opened: &EditedCaptions) -> OriginLoad;

    /// La vidéo change de nom : son origine la suit.
    fn follow_rename(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// Une phrase telle que la page l'affiche.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhraseView {
    /// Pour sauter à cet instant dans la vidéo.
    pub start_ms: i64,
    /// L'heure lisible (« 01:24 »).
    pub time: String,
    pub text: String,
}

/// Ce que la page reçoit à l'ouverture : les phrases, dans l'ordre du temps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorView {
    pub phrases: Vec<PhraseView>,
    /// Le chemin de la vidéo, décidé par le cœur : la page en tire l'adresse du lecteur (protocole
    /// `asset`, dont la portée est limitée à ce seul fichier).
    pub video_path: String,
}

/// Pourquoi l'éditeur ne s'ouvre pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeginError {
    /// Le `.srt` est absent ou illisible, ou vide sans origine à laquelle revenir.
    Unreadable,
    /// L'éditeur est déjà ouvert pour une autre vidéo.
    OtherVideoOpen,
}

/// Ce que donne une demande d'ouverture réussie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begun {
    Started,
    /// L'éditeur de cette vidéo est déjà ouvert : on le remet devant.
    AlreadyOpen,
}

/// Ce que donne « Enregistrer ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveResult {
    /// Le `.srt` est écrit ; les phrases restantes (les phrases vidées sont retirées).
    Saved(Vec<PhraseView>),
    /// Des textes ne respectent pas les règles : rien n'est écrit.
    Invalid(Vec<PhraseProblem>),
    /// Le `.srt` n'a pas pu être remplacé : il est intact.
    WriteFailed,
    /// Les textes reçus ne correspondent pas aux phrases (page désynchronisée) ou aucun éditeur ouvert.
    Refused,
}

/// Ce que donne « Remplacer ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplaceResult {
    /// Au moins une phrase est corrigée, ou signalée parce que trop longue une fois remplacée.
    Done(Replacement),
    /// Aucune phrase ne contient le texte cherché.
    NothingFound,
    /// Le texte cherché ou celui de remplacement ne convient pas.
    Rejected(ReplaceError),
    /// Les textes reçus ne correspondent pas aux phrases, ou aucun éditeur n'est ouvert.
    Refused,
}

/// Ce que donne « Revenir au texte d'origine ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevertResult {
    /// Les phrases de la transcription de départ, à montrer dans l'éditeur (rien n'est écrit).
    Reverted(Vec<PhraseView>),
    /// La transcription de départ est gardée mais ne se lit pas.
    OriginUnreadable,
    /// Aucun éditeur ouvert.
    Refused,
}

struct Session {
    /// La fenêtre de fin d'où vient l'éditeur : elle dit où est la vidéo, même renommée.
    finish_id: u32,
    video: PathBuf,
    /// Les phrases telles que le `.srt` les avait à l'ouverture : la transcription de départ si aucune
    /// n'est gardée encore (le `.srt` n'a alors jamais été enregistré par l'éditeur).
    loaded: EditedCaptions,
    captions: EditedCaptions,
}

/// Ce qui sert à écrire, copié hors du verrou.
struct Snapshot {
    video: PathBuf,
    loaded: EditedCaptions,
    captions: EditedCaptions,
}

#[derive(Clone)]
pub struct CaptionsEditing {
    slot: Arc<Mutex<Option<Session>>>,
    origin: Arc<dyn CaptionOriginStore>,
}

impl CaptionsEditing {
    /// `origin` : où la transcription de départ est gardée (un dossier temporaire dans les tests).
    pub fn new(origin: Arc<dyn CaptionOriginStore>) -> Self {
        Self {
            slot: Arc::default(),
            origin,
        }
    }

    /// Lit le `.srt` de la vidéo et ouvre la correction. Une autre vidéo déjà en correction : refus.
    pub fn begin(&self, finish_id: u32, video: PathBuf) -> Result<Begun, BeginError> {
        match self.open_finish_id() {
            Some(open) if open == finish_id => return Ok(Begun::AlreadyOpen),
            Some(_) => return Err(BeginError::OtherVideoOpen),
            None => {}
        }
        let captions = SrtFile::of_video(&video)
            .read()
            .map_err(|_| BeginError::Unreadable)?;
        // Toutes les phrases vidées et enregistrées : le `.srt` est vide, mais son origine permet d'y revenir.
        if captions.is_empty()
            && !matches!(self.origin.load(&video, &captions), OriginLoad::Kept(_))
        {
            return Err(BeginError::Unreadable);
        }
        let mut slot = self.slot();
        if slot.is_some() {
            return Err(BeginError::OtherVideoOpen);
        }
        *slot = Some(Session {
            finish_id,
            video,
            loaded: captions.clone(),
            captions,
        });
        Ok(Begun::Started)
    }

    /// La fenêtre de fin de la vidéo en correction, s'il y en a une.
    pub fn open_finish_id(&self) -> Option<u32> {
        self.slot().as_ref().map(|session| session.finish_id)
    }

    /// Les phrases à afficher ; `None` sans correction en cours.
    pub fn view(&self) -> Option<EditorView> {
        self.slot().as_ref().map(|session| EditorView {
            phrases: phrase_views(&session.captions),
            video_path: session.video.to_string_lossy().into_owned(),
        })
    }

    /// « Enregistrer » : applique les textes (validés ici), remplace le `.srt` d'un coup. `video_now`
    /// est la vidéo telle que la fenêtre de fin la voit (renommée depuis l'ouverture, le `.srt` l'a
    /// suivie) ; sans réponse, la dernière connue.
    pub fn save(&self, texts: &[String], video_now: Option<PathBuf>) -> SaveResult {
        let Some(before) = self.snapshot() else {
            return SaveResult::Refused;
        };
        let video = video_now.unwrap_or(before.video);
        let kept = match before.captions.with_texts(texts) {
            Ok(corrected) => corrected.without_emptied(),
            Err(EditError::Invalid(problems)) => return SaveResult::Invalid(problems),
            Err(EditError::WrongCount) => return SaveResult::Refused,
        };
        self.keep_origin(&video, &before.loaded);
        if SrtFile::of_video(&video).write(&kept).is_err() {
            return SaveResult::WriteFailed;
        }
        let views = phrase_views(&kept);
        if let Some(session) = self.slot().as_mut() {
            session.captions = kept;
            session.video = video;
        }
        SaveResult::Saved(views)
    }

    /// « Remplacer » : change `search` en `replacement` dans les textes affichés (corrections en cours
    /// comprises), sans rien écrire : le résultat est une correction comme une autre, à enregistrer.
    pub fn replace(&self, texts: &[String], search: &str, replacement: &str) -> ReplaceResult {
        let phrase_count = self
            .slot()
            .as_ref()
            .map(|session| session.captions.cues().len());
        if phrase_count != Some(texts.len()) {
            return ReplaceResult::Refused;
        }
        match replace_everywhere(texts, search, replacement) {
            Ok(done) if done.is_nothing_found() => ReplaceResult::NothingFound,
            Ok(done) => ReplaceResult::Done(done),
            Err(error) => ReplaceResult::Rejected(error),
        }
    }

    /// « Revenir au texte d'origine » : les phrases de la transcription de départ remplacent celles de
    /// l'éditeur (le créateur a confirmé) ; rien n'est écrit avant « Enregistrer ». Sans origine gardée,
    /// le `.srt` d'ouverture, jamais enregistré, est l'origine. `video_now` : voir `save`.
    pub fn revert_to_origin(&self, video_now: Option<PathBuf>) -> RevertResult {
        let Some(before) = self.snapshot() else {
            return RevertResult::Refused;
        };
        let video = video_now.unwrap_or(before.video);
        let origin = match self.origin.load(&video, &before.loaded) {
            OriginLoad::Kept(origin) => origin,
            OriginLoad::Absent => before.loaded,
            OriginLoad::Unreadable => return RevertResult::OriginUnreadable,
        };
        let views = phrase_views(&origin);
        if let Some(session) = self.slot().as_mut() {
            session.captions = origin;
            session.video = video;
        }
        RevertResult::Reverted(views)
    }

    /// La correction est finie (fenêtre fermée) : on oublie la vidéo.
    pub fn end(&self) {
        self.slot().take();
    }

    /// Garde la transcription de départ avant d'écraser le `.srt` (une seule fois). Un échec ne bloque
    /// pas l'enregistrement : le créateur veut d'abord ses corrections ; le retour à l'origine se rabat
    /// alors sur le `.srt` d'ouverture.
    fn keep_origin(&self, video: &Path, loaded: &EditedCaptions) {
        if let Err(error) = self.origin.keep_once(video, loaded) {
            eprintln!(
                "éditeur des sous-titres : origine non gardée ({:?})",
                error.kind()
            );
        }
    }

    /// Une copie de ce qui sert à écrire : la lecture du disque se fait sans tenir le verrou.
    fn snapshot(&self) -> Option<Snapshot> {
        self.slot().as_ref().map(|session| Snapshot {
            video: session.video.clone(),
            loaded: session.loaded.clone(),
            captions: session.captions.clone(),
        })
    }

    fn slot(&self) -> MutexGuard<'_, Option<Session>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn phrase_views(captions: &EditedCaptions) -> Vec<PhraseView> {
    captions
        .cues()
        .iter()
        .map(|cue| PhraseView {
            start_ms: cue.start_ms(),
            time: cue.time_label(),
            text: cue.text().to_string(),
        })
        .collect()
}
